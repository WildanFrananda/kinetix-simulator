use std::path::Path;

use kinetix_simulator::config::ScenarioConfig;
use kinetix_simulator::domain::engine::run_simulation;

fn small_config(seed: u64) -> ScenarioConfig {
    let mut cfg = ScenarioConfig::from_path(Path::new("config/default_indonesia.toml"))
        .expect("default config must load");
    cfg.simulation.seed = seed;
    cfg.simulation.days = 14;
    cfg.simulation.buyer_count = 80;
    cfg.simulation.merchant_count = 12;
    cfg.simulation.courier_count = 16;
    cfg.simulation.product_count = 36;
    cfg.simulation.base_daily_sessions = 45.0;
    return cfg;
}

#[test]
fn identical_seed_produces_identical_simulation_outputs() {
    let cfg = small_config(424242);
    let first = run_simulation(&cfg, |_| {});
    let second = run_simulation(&cfg, |_| {});

    assert!(!first.orders.is_empty());
    assert_eq!(first.sessions.len(), second.sessions.len());
    assert_eq!(first.orders.len(), second.orders.len());
    assert_eq!(first.fraud_labels.len(), second.fraud_labels.len());
    assert_eq!(first.daily_sku_demand.len(), second.daily_sku_demand.len());

    let first_orders_json = serde_json::to_string(&first.orders).expect("serialize first orders");
    let second_orders_json =
        serde_json::to_string(&second.orders).expect("serialize second orders");
    assert_eq!(first_orders_json, second_orders_json);

    let first_demand_json =
        serde_json::to_string(&first.daily_sku_demand).expect("serialize first demand");
    let second_demand_json =
        serde_json::to_string(&second.daily_sku_demand).expect("serialize second demand");
    assert_eq!(first_demand_json, second_demand_json);
}

#[test]
fn distinct_seeds_diverge() {
    let first = run_simulation(&small_config(101), |_| {});
    let second = run_simulation(&small_config(202), |_| {});

    let first_orders_json = serde_json::to_string(&first.orders).expect("serialize first");
    let second_orders_json = serde_json::to_string(&second.orders).expect("serialize second");
    assert_ne!(first_orders_json, second_orders_json);
}
