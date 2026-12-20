use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use tokio::sync::Semaphore;

use crate::config::ScenarioConfig;
use crate::domain::calendar::evaluate_day;
use crate::domain::distributions::sample_courier_gps_point;
use crate::domain::geography::indonesian_cities;
use crate::error::SimResult;
use crate::live::courier_ws::{
    build_duty_frame, build_location_batch_frame, send_courier_telemetry_session,
    CourierLocationPoint,
};
use crate::live::gateway_client::LabGatewayClient;
use crate::live::metrics::LiveMetrics;

#[derive(Debug, Clone)]
pub struct LiveRunOptions {
    pub gateway_url: String,
    pub ws_events_url: String,
    pub seller_host: String,
    pub buyer_bearer: Option<String>,
    pub courier_bearer: Option<String>,
    pub accept_self_signed_lab_tls: bool,
    pub duration_seconds: u64,
}

pub async fn run_live_lab_driver(
    cfg: &ScenarioConfig,
    opts: LiveRunOptions,
    metrics: LiveMetrics,
) -> SimResult<()> {
    let client = Arc::new(LabGatewayClient::new(
        &opts.gateway_url,
        opts.accept_self_signed_lab_tls,
    )?);

    let max_permits = (cfg.live.max_requests_per_second.ceil() as usize).max(1);
    let rate_limiter = Arc::new(Semaphore::new(max_permits));
    let deadline = Instant::now() + Duration::from_secs(opts.duration_seconds.max(1));

    let limiter_refill = Arc::clone(&rate_limiter);
    let refill_interval_ms = (1000.0 / cfg.live.max_requests_per_second).max(10.0) as u64;
    let refill_handle = tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(refill_interval_ms));
        while Instant::now() < deadline {
            ticker.tick().await;
            if limiter_refill.available_permits() < max_permits {
                limiter_refill.add_permits(1);
            }
        }
    });

    let mut handles = Vec::new();
    let queries = [
        "sepatu", "kopi", "kemeja", "charger", "tas", "kursi", "botol", "skincare",
    ];

    for worker_idx in 0..cfg.live.buyer_workers {
        let client_clone = Arc::clone(&client);
        let metrics_clone = metrics.clone();
        let limiter_clone = Arc::clone(&rate_limiter);
        let buyer_token = opts.buyer_bearer.clone();
        let seed = cfg.simulation.seed.wrapping_add(1000 + worker_idx as u64);
        let tick_ms = cfg.live.tick_interval_ms;

        handles.push(tokio::spawn(async move {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let mut seq = 0_u64;
            while Instant::now() < deadline {
                if let Ok(permit) = limiter_clone.acquire().await {
                    permit.forget();
                } else {
                    break;
                }
                let q = queries[rng.gen_range(0..queries.len())];
                let start = Instant::now();
                match client_clone
                    .search_products(q, buyer_token.as_deref())
                    .await
                {
                    Ok(status) => {
                        metrics_clone.record_http(
                            status,
                            start.elapsed().as_secs_f64() * 1000.0,
                            format!(
                                "buyer-{} GET /api/v1/products/search?q={} -> {}",
                                worker_idx, q, status
                            ),
                        );
                    }
                    Err(err) => {
                        metrics_clone.record_error(format!("buyer-{} error: {}", worker_idx, err));
                    }
                }

                if let Some(ref token) = buyer_token {
                    seq += 1;
                    let sku = format!("KXS-00-{:05}", rng.gen_range(1..=100));
                    let cart_start = Instant::now();
                    if let Ok(status) = client_clone.add_to_cart(token, &sku, 1).await {
                        metrics_clone.record_http(
                            status,
                            cart_start.elapsed().as_secs_f64() * 1000.0,
                            format!("buyer-{} POST /api/v1/cart/items -> {}", worker_idx, status),
                        );
                    }
                    if seq.is_multiple_of(3) {
                        let order_start = Instant::now();
                        let idem = format!("sim-live-{}-{}", worker_idx, seq);
                        if let Ok(status) = client_clone
                            .checkout_order(token, &idem, "Jl. Sudirman No. 12, Jakarta Selatan")
                            .await
                        {
                            metrics_clone.record_http(
                                status,
                                order_start.elapsed().as_secs_f64() * 1000.0,
                                format!("buyer-{} POST /api/v1/orders -> {}", worker_idx, status),
                            );
                        }
                    }
                }
                tokio::time::sleep(Duration::from_millis(tick_ms)).await;
            }
        }));
    }

    for worker_idx in 0..cfg.live.seller_workers {
        let client_clone = Arc::clone(&client);
        let metrics_clone = metrics.clone();
        let limiter_clone = Arc::clone(&rate_limiter);
        let seller_host = opts.seller_host.clone();
        let tick_ms = cfg.live.tick_interval_ms * 2;

        handles.push(tokio::spawn(async move {
            while Instant::now() < deadline {
                if let Ok(permit) = limiter_clone.acquire().await {
                    permit.forget();
                } else {
                    break;
                }
                let start = Instant::now();
                match client_clone.seller_bff_ping(&seller_host).await {
                    Ok(status) => {
                        metrics_clone.record_http(
                            status,
                            start.elapsed().as_secs_f64() * 1000.0,
                            format!("seller-{} GET /bff/session -> {}", worker_idx, status),
                        );
                    }
                    Err(err) => {
                        metrics_clone.record_error(format!("seller-{} error: {}", worker_idx, err));
                    }
                }
                tokio::time::sleep(Duration::from_millis(tick_ms)).await;
            }
        }));
    }

    for worker_idx in 0..cfg.live.courier_workers {
        let metrics_clone = metrics.clone();
        let ws_url = opts.ws_events_url.clone();
        let courier_token = opts.courier_bearer.clone();
        let seed = cfg.simulation.seed.wrapping_add(5000 + worker_idx as u64);
        let noise_meters = cfg.distributions.courier_gps_noise_meters;
        let batch_size = cfg.live.telemetry_batch_size.max(1);
        let tick_ms = cfg.live.tick_interval_ms * 3;

        handles.push(tokio::spawn(async move {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let cities = indonesian_cities();
            let city = cities[worker_idx % cities.len()];
            let dest_lat = city.latitude + 0.035;
            let dest_lon = city.longitude + 0.035;
            let mut step = 0_u32;

            while Instant::now() < deadline {
                let mut points = Vec::with_capacity(batch_size);
                for b in 0..batch_size {
                    let progress = (((step as usize + b) % 20) as f64) / 20.0;
                    let (lat, lon) = sample_courier_gps_point(
                        &mut rng,
                        city.latitude,
                        city.longitude,
                        dest_lat,
                        dest_lon,
                        progress,
                        noise_meters,
                    );
                    points.push(CourierLocationPoint {
                        latitude: lat,
                        longitude: lon,
                        heading_deg: 45.0,
                        speed_kmh: rng.gen_range(18.0..=42.0),
                        recorded_at: Utc::now().to_rfc3339(),
                    });
                }
                step += batch_size as u32;

                let frames = match (build_duty_frame(true), build_location_batch_frame(points)) {
                    (Ok(duty), Ok(batch)) => vec![duty, batch],
                    _ => Vec::new(),
                };
                if !frames.is_empty() {
                    let start = Instant::now();
                    match send_courier_telemetry_session(&ws_url, courier_token.as_deref(), &frames)
                        .await
                    {
                        Ok(sent) => {
                            metrics_clone.record_ws_frame(
                                start.elapsed().as_secs_f64() * 1000.0,
                                format!(
                                    "courier-{} WS /ws/v1/events sent {} frames",
                                    worker_idx, sent
                                ),
                            );
                        }
                        Err(err) => {
                            metrics_clone
                                .record_error(format!("courier-{} ws error: {}", worker_idx, err));
                        }
                    }
                }
                tokio::time::sleep(Duration::from_millis(tick_ms)).await;
            }
        }));
    }

    for handle in handles {
        let _ = handle.await;
    }
    let _ = refill_handle.await;

    let _ = evaluate_day(Utc::now().date_naive(), &cfg.calendar);
    return Ok(());
}
