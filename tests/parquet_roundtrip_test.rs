use std::fs::{self, File};
use std::path::Path;

use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use tempfile::tempdir;

use kinetix_simulator::config::ScenarioConfig;
use kinetix_simulator::domain::engine::run_simulation;
use kinetix_simulator::offline::jsonl_writer::write_events_jsonl;
use kinetix_simulator::offline::manifest::write_manifest_and_card;
use kinetix_simulator::offline::parquet_writer::write_all_parquet;

#[test]
fn parquet_jsonl_and_manifest_roundtrip_match_dataset() {
    let mut cfg = ScenarioConfig::from_path(Path::new("config/default_indonesia.toml"))
        .expect("default config must load");
    cfg.simulation.days = 10;
    cfg.simulation.buyer_count = 60;
    cfg.simulation.merchant_count = 12;
    cfg.simulation.courier_count = 12;
    cfg.simulation.product_count = 24;
    cfg.simulation.base_daily_sessions = 40.0;

    let dataset = run_simulation(&cfg, |_| {});
    let out_dir = tempdir().expect("create tempdir");

    let files = write_all_parquet(&dataset, out_dir.path()).expect("write parquet");
    assert_eq!(files.len(), 11);

    let jsonl_rows =
        write_events_jsonl(&dataset, &out_dir.path().join("events.jsonl")).expect("write jsonl");
    assert!(jsonl_rows >= dataset.sessions.len() + dataset.orders.len());

    let manifest = write_manifest_and_card(&cfg, &dataset, &files, out_dir.path())
        .expect("write manifest and card");
    assert!(manifest.synthetic);
    assert_eq!(manifest.licence, "CC-BY-4.0");
    assert_eq!(manifest.sha256_checksums.len(), 11);

    let demand_file = File::open(out_dir.path().join("daily_sku_demand.parquet"))
        .expect("open daily_sku_demand parquet");
    let reader = ParquetRecordBatchReaderBuilder::try_new(demand_file)
        .expect("build reader")
        .build()
        .expect("create reader");

    let mut total_rows = 0_usize;
    for batch_result in reader {
        let batch = batch_result.expect("read batch");
        total_rows += batch.num_rows();
    }
    assert_eq!(total_rows, dataset.daily_sku_demand.len());
    assert_eq!(
        total_rows,
        (cfg.simulation.days as usize) * cfg.simulation.product_count
    );

    let card = fs::read_to_string(out_dir.path().join("README.md")).expect("read card");
    assert!(card.contains("100% Synthetic Data Notice"));
    assert!(card.contains("license: cc-by-4.0"));
}
