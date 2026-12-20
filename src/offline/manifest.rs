use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::config::ScenarioConfig;
use crate::domain::entities::SimulationDataset;
use crate::error::SimResult;

#[derive(Debug, Clone, Serialize)]
pub struct DatasetManifest {
    pub dataset_name: String,
    pub synthetic: bool,
    pub licence: String,
    pub generator: String,
    pub generator_version: String,
    pub seed: u64,
    pub start_date: String,
    pub days: u32,
    pub currency: String,
    pub row_counts: BTreeMap<String, usize>,
    pub fraud_breakdown: BTreeMap<String, usize>,
    pub total_fraud_orders: usize,
    pub fraud_rate: f64,
    pub sha256_checksums: BTreeMap<String, String>,
}

pub fn write_manifest_and_card(
    cfg: &ScenarioConfig,
    dataset: &SimulationDataset,
    parquet_files: &[String],
    output_dir: &Path,
) -> SimResult<DatasetManifest> {
    let mut row_counts: BTreeMap<String, usize> = BTreeMap::new();
    row_counts.insert("users".to_string(), dataset.users.len());
    row_counts.insert("merchants".to_string(), dataset.merchants.len());
    row_counts.insert("products".to_string(), dataset.products.len());
    row_counts.insert("sessions".to_string(), dataset.sessions.len());
    row_counts.insert("orders".to_string(), dataset.orders.len());
    row_counts.insert("order_items".to_string(), dataset.order_items.len());
    row_counts.insert("payments".to_string(), dataset.payments.len());
    row_counts.insert("deliveries".to_string(), dataset.deliveries.len());
    row_counts.insert("reviews".to_string(), dataset.reviews.len());
    row_counts.insert("fraud_labels".to_string(), dataset.fraud_labels.len());
    row_counts.insert(
        "daily_sku_demand".to_string(),
        dataset.daily_sku_demand.len(),
    );

    let mut fraud_breakdown: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_fraud_orders = 0_usize;
    for label in &dataset.fraud_labels {
        if label.is_fraud {
            total_fraud_orders += 1;
            *fraud_breakdown.entry(label.fraud_type.clone()).or_insert(0) += 1;
        }
    }

    let fraud_rate = if dataset.orders.is_empty() {
        0.0
    } else {
        (total_fraud_orders as f64) / (dataset.orders.len() as f64)
    };

    let mut sha256_checksums: BTreeMap<String, String> = BTreeMap::new();
    for file_name in parquet_files {
        let digest = sha256_file(&output_dir.join(file_name))?;
        sha256_checksums.insert(file_name.clone(), digest);
    }

    let manifest = DatasetManifest {
        dataset_name: "kinetix-ecommerce-synthetic".to_string(),
        synthetic: true,
        licence: "CC-BY-4.0".to_string(),
        generator: "kinetix-simulator".to_string(),
        generator_version: env!("CARGO_PKG_VERSION").to_string(),
        seed: dataset.seed,
        start_date: cfg.simulation.start_date.format("%Y-%m-%d").to_string(),
        days: cfg.simulation.days,
        currency: cfg.simulation.currency.clone(),
        row_counts,
        fraud_breakdown,
        total_fraud_orders,
        fraud_rate,
        sha256_checksums,
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)?;
    fs::write(output_dir.join("manifest.json"), manifest_json)?;
    fs::write(
        output_dir.join("README.md"),
        render_hf_dataset_card(&manifest),
    )?;

    return Ok(manifest);
}

fn sha256_file(path: &Path) -> SimResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 65_536];
    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    return Ok(hex::encode(hasher.finalize()));
}

fn render_hf_dataset_card(manifest: &DatasetManifest) -> String {
    let mut card = String::new();
    card.push_str("---\n");
    card.push_str("language:\n  - id\n  - en\n");
    card.push_str("license: cc-by-4.0\n");
    card.push_str("task_categories:\n  - tabular-classification\n  - time-series-forecasting\n");
    card.push_str("tags:\n  - synthetic\n  - ecommerce\n  - indonesia\n  - fraud-detection\n  - demand-forecasting\n  - kinetix\n");
    card.push_str("---\n\n");
    card.push_str("# Kinetix Indonesian E-Commerce Synthetic Dataset\n\n");
    card.push_str("> **100% Synthetic Data Notice:** Every user, merchant, order, payment, courier delivery, review, and fraud ring in this dataset is generated deterministically by the open-source Rust simulator `kinetix-simulator` (Apache-2.0). Zero real user or production records exist here.\n\n");
    card.push_str("## Provenance\n\n");
    card.push_str(&format!(
        "- **Generator:** `{}` v{}\n",
        manifest.generator, manifest.generator_version
    ));
    card.push_str(&format!("- **Deterministic Seed:** `{}`\n", manifest.seed));
    card.push_str(&format!(
        "- **Simulated Horizon:** `{}` ({} days)\n",
        manifest.start_date, manifest.days
    ));
    card.push_str(&format!("- **Currency:** `{}`\n", manifest.currency));
    card.push_str("- **Licence:** CC BY 4.0\n\n");
    card.push_str("## Stochastic Structure\n\n");
    card.push_str("- **Arrivals:** Non-homogeneous Poisson process with WIB/WITA/WIT diurnal curves, weekly seasonality, Indonesian Payday (`25th–2nd`), Twin-Date promos, Harbolnas (`11.11` & `12.12`), Ramadan ramp, and Lebaran drop.\n");
    card.push_str("- **Catalogue & Buyers:** 12 canonical Kinetix categories, Zipf SKU popularity, Latent Dirichlet buyer affinities, Logit price elasticity, Lognormal basket values, and Hawkes flash-sale bursts.\n");
    card.push_str("- **Fulfilment & Reviews:** 16 Indonesian cities with wet-season monsoon and rush-hour congestion delay factors, Gaussian GPS telemetry noise, and Ordinal Logit 1–5 star ratings.\n");
    card.push_str("- **Ground-Truth Fraud Rings:** Five labelled attack patterns (`account_takeover`, `promo_voucher_abuse`, `fake_order_brushing`, `velocity_card_testing`, `merchant_buyer_courier_collusion`).\n\n");
    card.push_str("## Table Row Counts\n\n");
    card.push_str("| Table | Rows |\n| --- | ---: |\n");
    for (table, count) in &manifest.row_counts {
        card.push_str(&format!("| `{}.parquet` | {} |\n", table, count));
    }
    card.push_str("\n## Injected Ground-Truth Fraud Breakdown\n\n");
    card.push_str(&format!(
        "Total labelled fraud orders: **{}** ({:.2}% of orders).\n\n",
        manifest.total_fraud_orders,
        manifest.fraud_rate * 100.0
    ));
    card.push_str("| Fraud Type | Orders |\n| --- | ---: |\n");
    for (kind, count) in &manifest.fraud_breakdown {
        card.push_str(&format!("| `{}` | {} |\n", kind, count));
    }
    card.push_str("\n## Limitations and Intended Use\n\n");
    card.push_str("- Intended for ML pipeline verification, demand-forecasting benchmarks, fraud-ring feature engineering, and academic reproducibility.\n");
    card.push_str("- Must **not** be treated as evidence of real human consumer behaviour without validation on real datasets.\n");
    return card;
}
