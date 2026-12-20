use std::env;
use std::path::PathBuf;

use chrono::Utc;
use clap::{Parser, Subcommand};
use tokio::sync::watch;

use kinetix_simulator::config::ScenarioConfig;
use kinetix_simulator::domain::calendar::evaluate_day;
use kinetix_simulator::domain::engine::run_simulation;
use kinetix_simulator::error::{SimResult, SimulatorError};
use kinetix_simulator::importer::official_store::{
    run_official_store_import, OfficialStoreImportOptions,
};
use kinetix_simulator::live::actors::{run_live_lab_driver, LiveRunOptions};
use kinetix_simulator::live::metrics::LiveMetrics;
use kinetix_simulator::offline::csv_writer::write_daily_sku_demand_csv;
use kinetix_simulator::offline::jsonl_writer::write_events_jsonl;
use kinetix_simulator::offline::manifest::write_manifest_and_card;
use kinetix_simulator::offline::parquet_writer::write_all_parquet;
use kinetix_simulator::tui::dashboard::run_live_tui;

#[derive(Debug, Parser)]
#[command(
    name = "kinetix-simulator",
    version,
    about = "Deterministic Indonesian e-commerce traffic simulator, synthetic dataset generator, and Official Store ABO importer (lab and offline only)."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    ValidateConfig {
        #[arg(long)]
        config: PathBuf,
    },
    Generate {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = false)]
        with_jsonl: bool,
        #[arg(long, default_value_t = false)]
        with_demand_csv: bool,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        days: Option<u32>,
    },
    Live {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        gateway_url: String,
        #[arg(long)]
        ws_events_url: Option<String>,
        #[arg(long, default_value = "seller.lab.local")]
        seller_host: String,
        #[arg(long)]
        duration_seconds: Option<u64>,
        #[arg(long, default_value_t = false)]
        no_tui: bool,
        #[arg(long, default_value_t = false)]
        accept_self_signed_lab_tls: bool,
    },
    ImportOfficialStore {
        #[arg(long)]
        abo_path: PathBuf,
        #[arg(long)]
        pricing_config: PathBuf,
        #[arg(long)]
        gateway_url: String,
        #[arg(long)]
        image_base_url: Option<String>,
        #[arg(long, default_value_t = 2000)]
        max_items: usize,
        #[arg(long, default_value_t = 5.0)]
        requests_per_second: f64,
        #[arg(long, default_value_t = false)]
        dry_run: bool,
        #[arg(long, default_value_t = false)]
        accept_self_signed_lab_tls: bool,
    },
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| return tracing_subscriber::EnvFilter::new("info")),
        )
        .json()
        .init();

    let cli = Cli::parse();
    if let Err(err) = execute(cli).await {
        eprintln!("ERROR: {}", err);
        std::process::exit(1);
    }
}

async fn execute(cli: Cli) -> SimResult<()> {
    match cli.command {
        Commands::ValidateConfig { config } => {
            let parsed = ScenarioConfig::from_path(&config)?;
            println!(
                "Configuration valid: seed={}, days={}, buyers={}, products={}",
                parsed.simulation.seed,
                parsed.simulation.days,
                parsed.simulation.buyer_count,
                parsed.simulation.product_count
            );
            return Ok(());
        }
        Commands::Generate {
            config,
            output,
            with_jsonl,
            with_demand_csv,
            seed,
            days,
        } => {
            let mut parsed = ScenarioConfig::from_path(&config)?;
            if let Some(s) = seed {
                parsed.simulation.seed = s;
            }
            if let Some(d) = days {
                parsed.simulation.days = d;
            }
            parsed.validate()?;

            let dataset = run_simulation(&parsed, |progress| {
                if progress.current_day == 1
                    || progress.current_day == progress.total_days
                    || progress.current_day % 30 == 0
                {
                    eprintln!(
                        "day {}/{} regime={} sessions={} orders={} fraud={}",
                        progress.current_day,
                        progress.total_days,
                        progress.current_regime,
                        progress.sessions_generated,
                        progress.orders_generated,
                        progress.fraud_orders_generated
                    );
                }
            });

            let parquet_files = write_all_parquet(&dataset, &output)?;
            if with_jsonl {
                let _ = write_events_jsonl(&dataset, &output.join("events.jsonl"))?;
            }
            if with_demand_csv {
                let _ = write_daily_sku_demand_csv(
                    &dataset.daily_sku_demand,
                    &output.join("daily_sku_demand.csv"),
                )?;
            }
            let manifest = write_manifest_and_card(&parsed, &dataset, &parquet_files, &output)?;
            println!("{}", serde_json::to_string_pretty(&manifest)?);
            return Ok(());
        }
        Commands::Live {
            config,
            gateway_url,
            ws_events_url,
            seller_host,
            duration_seconds,
            no_tui,
            accept_self_signed_lab_tls,
        } => {
            let parsed = ScenarioConfig::from_path(&config)?;
            let derived_ws = ws_events_url.unwrap_or_else(|| {
                let ws_scheme = gateway_url
                    .replace("https://", "wss://")
                    .replace("http://", "ws://");
                return format!("{}/ws/v1/events", ws_scheme.trim_end_matches('/'));
            });
            let cal = evaluate_day(Utc::now().date_naive(), &parsed.calendar);
            let metrics = LiveMetrics::new(
                parsed.live.buyer_workers,
                parsed.live.seller_workers,
                parsed.live.courier_workers,
                cal.regime.as_str().to_string(),
            );
            let run_opts = LiveRunOptions {
                gateway_url,
                ws_events_url: derived_ws,
                seller_host,
                buyer_bearer: env::var("KINETIX_SIM_BUYER_BEARER").ok(),
                courier_bearer: env::var("KINETIX_SIM_COURIER_BEARER").ok(),
                accept_self_signed_lab_tls,
                duration_seconds: duration_seconds.unwrap_or(parsed.live.duration_seconds),
            };

            if no_tui {
                run_live_lab_driver(&parsed, run_opts, metrics.clone()).await?;
                let snap = metrics.snapshot();
                println!(
                    "completed elapsed={:.2}s requests={} errors={} ws_frames={} rps={:.2} p50={:.1}ms p95={:.1}ms p99={:.1}ms",
                    snap.elapsed_seconds,
                    snap.total_requests,
                    snap.total_errors,
                    snap.total_ws_frames,
                    snap.requests_per_second,
                    snap.p50_ms,
                    snap.p95_ms,
                    snap.p99_ms
                );
                return Ok(());
            }

            let (tx, rx) = watch::channel(false);
            let driver_metrics = metrics.clone();
            let driver_handle = tokio::spawn(async move {
                let res = run_live_lab_driver(&parsed, run_opts, driver_metrics).await;
                let _ = tx.send(true);
                return res;
            });

            let tui_result = tokio::task::spawn_blocking(move || {
                return run_live_tui(metrics, rx);
            })
            .await
            .map_err(|err| return SimulatorError::Config(format!("tui task failed: {}", err)))?;
            tui_result?;

            let driver_result = driver_handle.await.map_err(|err| {
                return SimulatorError::Config(format!("driver task failed: {}", err));
            })?;
            driver_result?;
            return Ok(());
        }
        Commands::ImportOfficialStore {
            abo_path,
            pricing_config,
            gateway_url,
            image_base_url,
            max_items,
            requests_per_second,
            dry_run,
            accept_self_signed_lab_tls,
        } => {
            let seller_bearer = if dry_run {
                String::new()
            } else {
                env::var("KINETIX_SIM_SELLER_BEARER").map_err(|_| {
                    return SimulatorError::Config(
                        "KINETIX_SIM_SELLER_BEARER environment variable is required unless --dry-run is set".to_string(),
                    );
                })?
            };

            let summary = run_official_store_import(
                &pricing_config,
                OfficialStoreImportOptions {
                    abo_path,
                    gateway_url,
                    accept_self_signed_lab_tls,
                    seller_bearer,
                    staff_bearer: env::var("KINETIX_SIM_STAFF_BEARER").ok(),
                    merchant_principal_id: env::var("KINETIX_SIM_OFFICIAL_MERCHANT_PRINCIPAL_ID")
                        .ok(),
                    warehouse_bin_code: env::var("KINETIX_SIM_WAREHOUSE_BIN_CODE").ok(),
                    image_base_url,
                    max_items,
                    requests_per_second,
                    dry_run,
                },
            )
            .await?;

            println!("{}", serde_json::to_string_pretty(&summary)?);
            return Ok(());
        }
    }
}
