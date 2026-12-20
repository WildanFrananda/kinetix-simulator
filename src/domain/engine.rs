use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDateTime, NaiveTime};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use uuid::Uuid;

use crate::config::ScenarioConfig;
use crate::domain::calendar::{diurnal_hour_weight, evaluate_day, utc_hour_to_local_hour};
use crate::domain::distributions::{
    build_zipf_cdf, logit_purchase_probability, sample_courier_gps_point, sample_dirichlet,
    sample_from_cdf, sample_hawkes_burst_offsets_minutes, sample_lognormal_basket_idr,
    sample_markov_session, sample_nhpp_day_minutes, sample_ordinal_logit_rating, SessionState,
};
use crate::domain::entities::{
    DailySkuDemandRecord, DeliveryRecord, FraudLabelRecord, MerchantRecord, OrderItemRecord,
    OrderRecord, PaymentRecord, ProductRecord, ReviewRecord, SessionRecord, SimulationDataset,
    UserRecord,
};
use crate::domain::fraud::{FraudRingDirectory, FraudType};
use crate::domain::geography::{
    delivery_delay_multiplier, haversine_km, pick_city_by_weight, IndonesianCity,
};
use crate::domain::taxonomy::canonical_categories;

#[derive(Debug, Clone)]
struct BuyerAgent {
    record: UserRecord,
    city: IndonesianCity,
    category_cdf: Vec<f64>,
    category_probs: Vec<f64>,
}

#[derive(Debug, Clone)]
struct MerchantAgent {
    record: MerchantRecord,
    city: IndonesianCity,
}

#[derive(Debug, Clone)]
struct CourierAgent {
    principal_id: String,
    city: IndonesianCity,
}

#[derive(Debug, Clone, Default)]
struct DailyDemandAccumulator {
    units_sold: u32,
    order_count: u32,
    gross_revenue_idr: i64,
    price_sum: f64,
    discount_ratio_sum: f64,
    flash_sale_seen: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct SimulationProgress {
    pub current_day: u32,
    pub total_days: u32,
    pub sessions_generated: usize,
    pub orders_generated: usize,
    pub fraud_orders_generated: usize,
    pub current_regime: &'static str,
}

pub fn run_simulation<F>(cfg: &ScenarioConfig, mut on_day_progress: F) -> SimulationDataset
where
    F: FnMut(SimulationProgress),
{
    let mut rng = ChaCha8Rng::seed_from_u64(cfg.simulation.seed);
    let categories = canonical_categories();
    let start_ts = NaiveDateTime::new(cfg.simulation.start_date, NaiveTime::MIN);

    let merchants = build_merchants(&mut rng, cfg.simulation.merchant_count, start_ts);
    let couriers = build_couriers(&mut rng, cfg.simulation.courier_count);
    let buyers = build_buyers(
        &mut rng,
        cfg.simulation.buyer_count,
        cfg.distributions.dirichlet_alpha,
        start_ts,
    );
    let products = build_products(&mut rng, cfg.simulation.product_count, &merchants);
    let zipf_cdf = build_zipf_cdf(products.len(), cfg.distributions.zipf_exponent);
    let fraud_rings = FraudRingDirectory::build(
        &mut rng,
        &cfg.fraud,
        buyers.len(),
        merchants.len(),
        couriers.len(),
    );

    let mut category_product_indices: [Vec<usize>; 12] = std::array::from_fn(|_| return Vec::new());
    let mut merchant_product_indices: Vec<Vec<usize>> = vec![Vec::new(); merchants.len()];
    for (prod_idx, product) in products.iter().enumerate() {
        category_product_indices[product.category_id as usize].push(prod_idx);
        if let Some(m_idx) = merchants
            .iter()
            .position(|m| return m.record.merchant_principal_id == product.merchant_principal_id)
        {
            merchant_product_indices[m_idx].push(prod_idx);
        }
    }

    let mut sessions: Vec<SessionRecord> = Vec::new();
    let mut orders: Vec<OrderRecord> = Vec::new();
    let mut order_items: Vec<OrderItemRecord> = Vec::new();
    let mut payments: Vec<PaymentRecord> = Vec::new();
    let mut deliveries: Vec<DeliveryRecord> = Vec::new();
    let mut reviews: Vec<ReviewRecord> = Vec::new();
    let mut fraud_labels: Vec<FraudLabelRecord> = Vec::new();
    let mut daily_sku_demand: Vec<DailySkuDemandRecord> = Vec::new();

    let mut sequence_counter: u64 = 1;
    let mut fraud_count: usize = 0;

    for day_offset in 0..cfg.simulation.days {
        let current_date = cfg.simulation.start_date + Duration::days(day_offset as i64);
        let cal = evaluate_day(current_date, &cfg.calendar);

        let hourly_weights: [f64; 24] = std::array::from_fn(|utc_hour| {
            let wib_hour = utc_hour_to_local_hour(
                utc_hour as u32,
                crate::domain::geography::IndonesiaTimezone::Wib,
            );
            return diurnal_hour_weight(wib_hour, cal.is_ramadan);
        });

        let expected_sessions = cfg.simulation.base_daily_sessions * cal.demand_multiplier;
        let mut arrivals: Vec<(u32, bool)> =
            sample_nhpp_day_minutes(&mut rng, expected_sessions, &hourly_weights)
                .into_iter()
                .map(|minute| return (minute, false))
                .collect();

        let flash_prob = if cal.is_harbolnas {
            0.95
        } else if cal.is_twin_date || cal.is_payday {
            (cfg.distributions.flash_sale_trigger_probability * 3.5).min(0.85)
        } else {
            cfg.distributions.flash_sale_trigger_probability
        };

        if rng.gen::<f64>() < flash_prob {
            let burst_start_minute = rng.gen_range(600..=1140);
            let burst_base_rate = (expected_sessions * 0.04).clamp(4.0, 45.0);
            let burst_offsets = sample_hawkes_burst_offsets_minutes(
                &mut rng,
                burst_base_rate,
                cfg.distributions.hawkes_branching_ratio,
                cfg.distributions.hawkes_decay_per_hour,
                2.0,
            );
            for offset in burst_offsets {
                arrivals.push(((burst_start_minute + offset).min(1439), true));
            }
        }

        arrivals.sort_by_key(|item| return item.0);

        let mut day_demand_map: BTreeMap<usize, DailyDemandAccumulator> = BTreeMap::new();

        for (minute_of_day, is_flash_sale_burst) in arrivals {
            let fraud_decision = fraud_rings.decide(&mut rng, &cfg.fraud);
            let buyer_idx = fraud_decision
                .override_buyer_index
                .unwrap_or_else(|| return rng.gen_range(0..buyers.len()));
            let buyer = &buyers[buyer_idx];

            let chosen_product_idx = select_product(
                &mut rng,
                buyer,
                &products,
                &zipf_cdf,
                &category_product_indices,
                &merchant_product_indices,
                fraud_decision.override_merchant_index,
                fraud_decision.force_high_value_electronics,
            );
            let primary_product = &products[chosen_product_idx];
            let merchant_idx = merchants
                .iter()
                .position(|m| {
                    return m.record.merchant_principal_id == primary_product.merchant_principal_id;
                })
                .unwrap_or(0);
            let merchant = &merchants[merchant_idx];

            let discount_ratio = if fraud_decision.force_voucher_stack {
                rng.gen_range(0.32..=0.50)
            } else if is_flash_sale_burst || cal.is_harbolnas {
                rng.gen_range(0.18..=0.40)
            } else if cal.is_twin_date || cal.is_payday {
                rng.gen_range(0.08..=0.20)
            } else if rng.gen::<f64>() < 0.25 {
                rng.gen_range(0.03..=0.12)
            } else {
                0.0
            };

            let price_ratio = 1.0 - discount_ratio;
            let affinity = buyer.category_probs[primary_product.category_id as usize];
            let purchase_prob = logit_purchase_probability(
                0.24,
                price_ratio,
                cfg.distributions.price_elasticity_beta,
                is_flash_sale_burst,
                affinity,
            );

            let force_convert = fraud_decision.fraud_type.is_fraud();
            let trace = sample_markov_session(&mut rng, purchase_prob, force_convert);

            let second = rng.gen_range(0..60);
            let event_dt = NaiveDateTime::new(
                current_date,
                NaiveTime::from_hms_opt(minute_of_day / 60, minute_of_day % 60, second)
                    .unwrap_or(NaiveTime::MIN),
            );
            let event_ts = format!("{}Z", event_dt.format("%Y-%m-%dT%H:%M:%S"));

            let session_id = deterministic_id("session", cfg.simulation.seed, sequence_counter);
            sequence_counter += 1;

            let session_device = if fraud_decision.fraud_type == FraudType::AccountTakeover {
                format!("DEV-ATO-{:06}", rng.gen_range(100_000..999_999))
            } else if fraud_decision.fraud_type == FraudType::PromoVoucherAbuse {
                format!(
                    "DEV-FARM-{}",
                    fraud_decision
                        .fraud_ring_id
                        .as_deref()
                        .unwrap_or("RING-PROMO-001")
                )
            } else {
                buyer.record.device_fingerprint.clone()
            };

            let session_city = if fraud_decision.fraud_type == FraudType::AccountTakeover {
                let alt_city = pick_city_by_weight(rng.gen::<f64>());
                alt_city.city.to_string()
            } else {
                buyer.record.city.clone()
            };

            let states_path = trace
                .states
                .iter()
                .map(|s| return s.as_str())
                .collect::<Vec<&str>>()
                .join(">");

            sessions.push(SessionRecord {
                session_id: session_id.clone(),
                buyer_principal_id: buyer.record.principal_id.clone(),
                started_at: event_ts.clone(),
                duration_seconds: trace.duration_seconds,
                calendar_regime: cal.regime.as_str().to_string(),
                is_flash_sale_burst,
                states_path,
                converted: trace.converted,
                device_fingerprint: session_device.clone(),
                city: session_city,
            });

            if !trace.converted {
                continue;
            }

            let order_id = deterministic_id("order", cfg.simulation.seed, sequence_counter);
            sequence_counter += 1;

            let target_basket = sample_lognormal_basket_idr(
                &mut rng,
                cfg.distributions.basket_lognormal_mu,
                cfg.distributions.basket_lognormal_sigma,
            );

            let quantity = if fraud_decision.force_small_probe_amount {
                1_u32
            } else if fraud_decision.force_high_value_electronics {
                rng.gen_range(2..=5)
            } else {
                ((target_basket / primary_product.base_price_idr.max(15_000)) as u32).clamp(1, 6)
            };

            let unit_price = if fraud_decision.force_small_probe_amount {
                15_000_i64
            } else {
                primary_product.base_price_idr
            };

            let subtotal_idr = unit_price * (quantity as i64);
            let discount_idr = ((subtotal_idr as f64) * discount_ratio).round() as i64;
            let distance_km = haversine_km(
                merchant.city.latitude,
                merchant.city.longitude,
                buyer.city.latitude,
                buyer.city.longitude,
            )
            .max(1.2);
            let total_weight_kg =
                ((primary_product.weight_grams * (quantity as i32)) as f64 / 1000.0).max(0.5);
            let shipping_fee_idr = ((9_000.0 + distance_km * 120.0 + total_weight_kg * 6_500.0)
                / 500.0)
                .round() as i64
                * 500;
            let final_total_idr = (subtotal_idr - discount_idr).max(5_000) + shipping_fee_idr;

            let voucher_code = if discount_idr > 0 {
                if cal.is_harbolnas {
                    format!("HARBOLNAS{}", current_date.month())
                } else if fraud_decision.force_voucher_stack {
                    "WELCOME50".to_string()
                } else if is_flash_sale_burst {
                    "FLASHDEAL".to_string()
                } else {
                    "HEMAT10".to_string()
                }
            } else {
                String::new()
            };

            let payment_failed = fraud_decision.payment_declined_burst && rng.gen::<f64>() < 0.72;
            let order_status = if payment_failed
                || (!fraud_decision.fraud_type.is_fraud() && rng.gen::<f64>() < 0.03)
            {
                "CANCELLED"
            } else {
                "COMPLETED"
            };

            if fraud_decision.fraud_type.is_fraud() {
                fraud_count += 1;
            }

            orders.push(OrderRecord {
                order_id: order_id.clone(),
                session_id: session_id.clone(),
                buyer_principal_id: buyer.record.principal_id.clone(),
                merchant_principal_id: merchant.record.merchant_principal_id.clone(),
                created_at: event_ts.clone(),
                order_date: current_date.format("%Y-%m-%d").to_string(),
                status: order_status.to_string(),
                calendar_regime: cal.regime.as_str().to_string(),
                is_flash_sale: is_flash_sale_burst,
                subtotal_idr,
                discount_idr,
                shipping_fee_idr,
                final_total_idr,
                item_count: quantity,
                voucher_code,
                buyer_city: buyer.record.city.clone(),
                merchant_city: merchant.record.city.clone(),
                is_fraud: fraud_decision.fraud_type.is_fraud(),
                fraud_type: fraud_decision.fraud_type.as_str().to_string(),
            });

            order_items.push(OrderItemRecord {
                order_id: order_id.clone(),
                line_index: 1,
                sku: primary_product.sku.clone(),
                category_slug: primary_product.category_slug.clone(),
                quantity,
                unit_price_idr: unit_price,
                line_total_idr: subtotal_idr,
                weight_grams: primary_product.weight_grams,
            });

            let payment_id = deterministic_id("payment", cfg.simulation.seed, sequence_counter);
            sequence_counter += 1;
            let payment_methods = [
                "qris",
                "va_bca",
                "va_mandiri",
                "ewallet_gopay",
                "credit_card",
            ];
            let method = if fraud_decision.fraud_type == FraudType::VelocityCardTesting {
                "credit_card"
            } else {
                payment_methods[rng.gen_range(0..payment_methods.len())]
            };

            payments.push(PaymentRecord {
                payment_id,
                order_id: order_id.clone(),
                buyer_principal_id: buyer.record.principal_id.clone(),
                occurred_at: event_ts.clone(),
                method: method.to_string(),
                amount_idr: final_total_idr,
                status: if payment_failed {
                    "DECLINED".to_string()
                } else {
                    "SETTLED".to_string()
                },
                attempt_count: if fraud_decision.payment_declined_burst {
                    rng.gen_range(4..=12)
                } else {
                    1
                },
                device_fingerprint: session_device,
            });

            let courier_idx = fraud_decision.override_courier_index.unwrap_or_else(|| {
                let matching_city: Vec<usize> = couriers
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, c)| {
                        if c.city.code == merchant.city.code {
                            return Some(idx);
                        }
                        return None;
                    })
                    .collect();
                if !matching_city.is_empty() {
                    return matching_city[rng.gen_range(0..matching_city.len())];
                }
                return rng.gen_range(0..couriers.len());
            });
            let courier = &couriers[courier_idx];

            fraud_labels.push(FraudLabelRecord {
                order_id: order_id.clone(),
                buyer_principal_id: buyer.record.principal_id.clone(),
                merchant_principal_id: merchant.record.merchant_principal_id.clone(),
                courier_principal_id: courier.principal_id.clone(),
                occurred_at: event_ts.clone(),
                is_fraud: fraud_decision.fraud_type.is_fraud(),
                fraud_type: fraud_decision.fraud_type.as_str().to_string(),
                fraud_ring_id: fraud_decision.fraud_ring_id.unwrap_or_default(),
                signal_reason: fraud_decision.signal_reason,
            });

            if order_status == "COMPLETED" {
                let entry = day_demand_map.entry(chosen_product_idx).or_default();
                entry.units_sold += quantity;
                entry.order_count += 1;
                entry.gross_revenue_idr += final_total_idr;
                entry.price_sum += unit_price as f64;
                entry.discount_ratio_sum += discount_ratio;
                entry.flash_sale_seen |= is_flash_sale_burst;

                let local_hour = utc_hour_to_local_hour(minute_of_day / 60, buyer.city.timezone);
                let weather_mult =
                    delivery_delay_multiplier(buyer.city, current_date.month(), local_hour);
                let expected_minutes = ((28.0 + distance_km * 2.4) as u32).clamp(25, 4_320);
                let actual_minutes = fraud_decision
                    .force_instant_delivery_minutes
                    .unwrap_or_else(|| {
                        let jitter = rng.gen_range(0.85..=1.22);
                        return ((expected_minutes as f64) * weather_mult * jitter).round() as u32;
                    });

                let delivered_dt = event_dt + Duration::minutes(actual_minutes as i64);
                let delivered_ts = format!("{}Z", delivered_dt.format("%Y-%m-%dT%H:%M:%S"));
                let (final_gps_lat, final_gps_lon) = sample_courier_gps_point(
                    &mut rng,
                    merchant.city.latitude,
                    merchant.city.longitude,
                    buyer.city.latitude,
                    buyer.city.longitude,
                    1.0,
                    cfg.distributions.courier_gps_noise_meters,
                );
                let delivery_id =
                    deterministic_id("delivery", cfg.simulation.seed, sequence_counter);
                sequence_counter += 1;

                deliveries.push(DeliveryRecord {
                    delivery_id,
                    order_id: order_id.clone(),
                    courier_principal_id: courier.principal_id.clone(),
                    dispatched_at: event_ts.clone(),
                    delivered_at: delivered_ts.clone(),
                    distance_km: (distance_km * 100.0).round() / 100.0,
                    duration_minutes: actual_minutes,
                    expected_minutes,
                    weather_traffic_multiplier: (weather_mult * 1000.0).round() / 1000.0,
                    final_gps_lat,
                    final_gps_lon,
                    gps_ping_count: (actual_minutes / 5).clamp(2, 180),
                });

                let should_review =
                    fraud_decision.force_five_star_review || rng.gen::<f64>() < 0.34;
                if should_review {
                    let delay_hours =
                        (actual_minutes.saturating_sub(expected_minutes) as f64) / 60.0;
                    let rating = if fraud_decision.force_five_star_review {
                        5
                    } else {
                        sample_ordinal_logit_rating(
                            &mut rng,
                            cfg.distributions.base_rating_intercept,
                            cfg.distributions.delay_rating_penalty,
                            delay_hours,
                            discount_ratio,
                        )
                    };
                    let sentiment_bucket = match rating {
                        5 => "love",
                        4 => "happy",
                        3 => "neutral",
                        2 => "sadness",
                        _ => "anger",
                    };
                    let review_id =
                        deterministic_id("review", cfg.simulation.seed, sequence_counter);
                    sequence_counter += 1;
                    let review_dt = delivered_dt + Duration::hours(rng.gen_range(2..=72));
                    reviews.push(ReviewRecord {
                        review_id,
                        order_id: order_id.clone(),
                        sku: primary_product.sku.clone(),
                        buyer_principal_id: buyer.record.principal_id.clone(),
                        created_at: format!("{}Z", review_dt.format("%Y-%m-%dT%H:%M:%S")),
                        rating,
                        sentiment_bucket: sentiment_bucket.to_string(),
                    });
                }
            }
        }

        let day_of_week = current_date.weekday().num_days_from_monday() as u8;
        let date_str = current_date.format("%Y-%m-%d").to_string();
        for (prod_idx, product) in products.iter().enumerate() {
            let acc = day_demand_map.get(&prod_idx).cloned().unwrap_or_default();
            let avg_price = if acc.order_count > 0 {
                acc.price_sum / (acc.order_count as f64)
            } else {
                product.base_price_idr as f64
            };
            let avg_discount = if acc.order_count > 0 {
                acc.discount_ratio_sum / (acc.order_count as f64)
            } else {
                0.0
            };
            daily_sku_demand.push(DailySkuDemandRecord {
                date: date_str.clone(),
                sku: product.sku.clone(),
                category_slug: product.category_slug.clone(),
                category_id: product.category_id,
                merchant_principal_id: product.merchant_principal_id.clone(),
                units_sold: acc.units_sold,
                order_count: acc.order_count,
                gross_revenue_idr: acc.gross_revenue_idr,
                avg_unit_price_idr: avg_price,
                avg_discount_ratio: avg_discount,
                is_flash_sale_day: acc.flash_sale_seen,
                is_payday: cal.is_payday,
                is_twin_date: cal.is_twin_date,
                is_harbolnas: cal.is_harbolnas,
                is_ramadan: cal.is_ramadan,
                is_lebaran: cal.is_lebaran,
                is_weekend: cal.is_weekend,
                day_of_week,
                calendar_regime: cal.regime.as_str().to_string(),
            });
        }

        on_day_progress(SimulationProgress {
            current_day: day_offset + 1,
            total_days: cfg.simulation.days,
            sessions_generated: sessions.len(),
            orders_generated: orders.len(),
            fraud_orders_generated: fraud_count,
            current_regime: cal.regime.as_str(),
        });
    }

    let _ = categories;

    return SimulationDataset {
        seed: cfg.simulation.seed,
        users: buyers.into_iter().map(|b| return b.record).collect(),
        merchants: merchants.into_iter().map(|m| return m.record).collect(),
        products,
        sessions,
        orders,
        order_items,
        payments,
        deliveries,
        reviews,
        fraud_labels,
        daily_sku_demand,
    };
}

#[allow(clippy::too_many_arguments)]
fn select_product(
    rng: &mut ChaCha8Rng,
    buyer: &BuyerAgent,
    products: &[ProductRecord],
    zipf_cdf: &[f64],
    category_product_indices: &[Vec<usize>; 12],
    merchant_product_indices: &[Vec<usize>],
    override_merchant_index: Option<usize>,
    force_high_value_electronics: bool,
) -> usize {
    if let Some(m_idx) = override_merchant_index {
        if let Some(indices) = merchant_product_indices.get(m_idx) {
            if !indices.is_empty() {
                return indices[rng.gen_range(0..indices.len())];
            }
        }
    }
    if force_high_value_electronics {
        let elec = &category_product_indices[3];
        if !elec.is_empty() {
            return elec[rng.gen_range(0..elec.len())];
        }
    }
    if rng.gen::<f64>() < 0.62 {
        let cat_idx = sample_from_cdf(rng, &buyer.category_cdf);
        if let Some(indices) = category_product_indices.get(cat_idx) {
            if !indices.is_empty() {
                let sub_zipf = (rng.gen::<f64>().powf(1.8) * (indices.len() as f64)) as usize;
                return indices[sub_zipf.min(indices.len() - 1)];
            }
        }
    }
    let idx = sample_from_cdf(rng, zipf_cdf);
    return idx.min(products.len() - 1);
}

fn build_merchants(
    rng: &mut ChaCha8Rng,
    count: usize,
    start_ts: NaiveDateTime,
) -> Vec<MerchantAgent> {
    let categories = canonical_categories();
    let mut merchants = Vec::with_capacity(count);
    for idx in 0..count {
        let city = pick_city_by_weight(rng.gen::<f64>());
        let cat = categories[idx % categories.len()];
        let store_type = if idx == 0 {
            "official"
        } else if idx % 10 == 0 {
            "mall"
        } else {
            "regular"
        };
        let store_name = if idx == 0 {
            "Kinetix Official Store".to_string()
        } else {
            format!("Toko {} Nusantara {}", cat.name, idx + 1)
        };
        let created_dt = start_ts - Duration::days(rng.gen_range(15..=360));
        merchants.push(MerchantAgent {
            record: MerchantRecord {
                merchant_principal_id: deterministic_id("merchant", idx as u64 + 1, 1),
                store_name,
                store_type: store_type.to_string(),
                city: city.city.to_string(),
                province: city.province.to_string(),
                latitude: city.latitude + rng.gen_range(-0.04..0.04),
                longitude: city.longitude + rng.gen_range(-0.04..0.04),
                primary_category: cat.slug.to_string(),
                created_at: format!("{}Z", created_dt.format("%Y-%m-%dT%H:%M:%S")),
            },
            city,
        });
    }
    return merchants;
}

fn build_couriers(rng: &mut ChaCha8Rng, count: usize) -> Vec<CourierAgent> {
    let mut couriers = Vec::with_capacity(count);
    for idx in 0..count {
        let city = pick_city_by_weight(rng.gen::<f64>());
        couriers.push(CourierAgent {
            principal_id: deterministic_id("courier", idx as u64 + 1, 1),
            city,
        });
    }
    return couriers;
}

fn build_buyers(
    rng: &mut ChaCha8Rng,
    count: usize,
    dirichlet_alpha: f64,
    start_ts: NaiveDateTime,
) -> Vec<BuyerAgent> {
    let categories = canonical_categories();
    let mut buyers = Vec::with_capacity(count);
    for idx in 0..count {
        let city = pick_city_by_weight(rng.gen::<f64>());
        let probs = sample_dirichlet(rng, categories.len(), dirichlet_alpha);
        let mut cdf = Vec::with_capacity(probs.len());
        let mut cum = 0.0;
        let mut max_cat_idx = 0_usize;
        let mut max_prob = -1.0_f64;
        for (cat_idx, p) in probs.iter().enumerate() {
            cum += *p;
            cdf.push(cum);
            if *p > max_prob {
                max_prob = *p;
                max_cat_idx = cat_idx;
            }
        }
        if let Some(last) = cdf.last_mut() {
            *last = 1.0;
        }
        let created_dt = start_ts - Duration::days(rng.gen_range(1..=365));
        buyers.push(BuyerAgent {
            record: UserRecord {
                principal_id: deterministic_id("buyer", idx as u64 + 1, 1),
                city: city.city.to_string(),
                province: city.province.to_string(),
                timezone: city.timezone.code().to_string(),
                latitude: city.latitude + rng.gen_range(-0.05..0.05),
                longitude: city.longitude + rng.gen_range(-0.05..0.05),
                dominant_category: categories[max_cat_idx].slug.to_string(),
                price_sensitivity: (rng.gen_range(0.5_f64..=2.2_f64) * 100.0).round() / 100.0,
                device_fingerprint: format!("DEV-{:08X}", rng.gen::<u32>()),
                created_at: format!("{}Z", created_dt.format("%Y-%m-%dT%H:%M:%S")),
            },
            city,
            category_cdf: cdf,
            category_probs: probs,
        });
    }
    return buyers;
}

fn build_products(
    rng: &mut ChaCha8Rng,
    count: usize,
    merchants: &[MerchantAgent],
) -> Vec<ProductRecord> {
    let categories = canonical_categories();
    let category_base_prices: [i64; 12] = [
        185_000, 395_000, 225_000, 520_000, 685_000, 215_000, 68_000, 135_000, 345_000, 295_000,
        95_000, 175_000,
    ];
    let category_base_weights: [i32; 12] =
        [320, 850, 160, 420, 3200, 950, 500, 260, 780, 1100, 380, 540];
    let mut products = Vec::with_capacity(count);
    for idx in 0..count {
        let cat_idx = idx % categories.len();
        let cat = categories[cat_idx];
        let merchant = &merchants[idx % merchants.len()];
        let price_factor = rng.gen_range(0.55..=2.40);
        let base_price = (((category_base_prices[cat_idx] as f64) * price_factor) / 1000.0).round()
            as i64
            * 1000;
        let weight_factor = rng.gen_range(0.65..=1.80);
        let weight = ((category_base_weights[cat_idx] as f64) * weight_factor).round() as i32;
        products.push(ProductRecord {
            sku: format!("KXS-{:02}-{:05}", cat.class_id, idx + 1),
            merchant_principal_id: merchant.record.merchant_principal_id.clone(),
            title: format!("{} Series {} Edition", cat.name, idx + 1),
            category_slug: cat.slug.to_string(),
            category_id: cat.class_id,
            base_price_idr: base_price.max(20_000),
            weight_grams: weight.clamp(50, 50_000),
            zipf_rank: (idx + 1) as u32,
        });
    }
    return products;
}

pub fn deterministic_id(namespace: &str, seed: u64, seq: u64) -> String {
    let payload = format!("{}:{}:{}", namespace, seed, seq);
    return Uuid::new_v5(&Uuid::NAMESPACE_OID, payload.as_bytes()).to_string();
}

pub fn count_states_in_path(path: &str, state: SessionState) -> usize {
    let target = state.as_str();
    return path
        .split('>')
        .filter(|part| return *part == target)
        .count();
}
