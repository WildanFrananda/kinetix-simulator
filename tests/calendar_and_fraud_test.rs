use std::collections::BTreeSet;
use std::path::Path;

use chrono::NaiveDate;

use kinetix_simulator::config::ScenarioConfig;
use kinetix_simulator::domain::calendar::{diurnal_hour_weight, evaluate_day, CalendarRegime};
use kinetix_simulator::domain::engine::run_simulation;
use kinetix_simulator::domain::geography::{delivery_delay_multiplier, indonesian_cities};

#[test]
fn indonesian_calendar_regimes_lift_demand_as_configured() {
    let cfg = ScenarioConfig::from_path(Path::new("config/default_indonesia.toml"))
        .expect("default config must load");

    let normal = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 4, 15).expect("valid date"),
        &cfg.calendar,
    );
    let payday = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 4, 27).expect("valid date"),
        &cfg.calendar,
    );
    let twin = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 10, 10).expect("valid date"),
        &cfg.calendar,
    );
    let harbolnas_11 = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 11, 11).expect("valid date"),
        &cfg.calendar,
    );
    let harbolnas_12 = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 12, 12).expect("valid date"),
        &cfg.calendar,
    );
    let ramadan = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 3, 10).expect("valid date"),
        &cfg.calendar,
    );
    let lebaran = evaluate_day(
        NaiveDate::from_ymd_opt(2026, 3, 21).expect("valid date"),
        &cfg.calendar,
    );

    assert_eq!(normal.regime, CalendarRegime::Normal);
    assert_eq!(payday.regime, CalendarRegime::Payday);
    assert_eq!(twin.regime, CalendarRegime::TwinDate);
    assert_eq!(harbolnas_11.regime, CalendarRegime::Harbolnas);
    assert_eq!(harbolnas_12.regime, CalendarRegime::Harbolnas);
    assert_eq!(ramadan.regime, CalendarRegime::Ramadan);
    assert_eq!(lebaran.regime, CalendarRegime::Lebaran);

    assert!(payday.demand_multiplier > normal.demand_multiplier);
    assert!(twin.demand_multiplier > payday.demand_multiplier);
    assert!(harbolnas_11.demand_multiplier > twin.demand_multiplier);
    assert!(harbolnas_12.demand_multiplier > harbolnas_11.demand_multiplier);
    assert!(ramadan.demand_multiplier > normal.demand_multiplier);
    assert!(lebaran.demand_multiplier < ramadan.demand_multiplier);

    assert!(diurnal_hour_weight(4, true) > diurnal_hour_weight(4, false) * 2.0);
    let jakarta = indonesian_cities()[0];
    assert!(delivery_delay_multiplier(jakarta, 1, 18) > delivery_delay_multiplier(jakarta, 7, 14));
}

#[test]
fn all_five_ground_truth_fraud_rings_are_injected_consistently() {
    let mut cfg = ScenarioConfig::from_path(Path::new("config/default_indonesia.toml"))
        .expect("default config must load");
    cfg.simulation.days = 35;
    cfg.simulation.buyer_count = 160;
    cfg.simulation.merchant_count = 24;
    cfg.simulation.courier_count = 24;
    cfg.simulation.product_count = 48;
    cfg.simulation.base_daily_sessions = 110.0;

    let dataset = run_simulation(&cfg, |_| {});
    assert_eq!(dataset.orders.len(), dataset.fraud_labels.len());

    let mut seen_fraud_types: BTreeSet<String> = BTreeSet::new();
    for (order, label) in dataset.orders.iter().zip(dataset.fraud_labels.iter()) {
        assert_eq!(order.order_id, label.order_id);
        assert_eq!(order.is_fraud, label.is_fraud);
        assert_eq!(order.fraud_type, label.fraud_type);
        if label.is_fraud {
            assert!(!label.fraud_ring_id.is_empty());
            seen_fraud_types.insert(label.fraud_type.clone());
        }
    }

    for expected in [
        "account_takeover",
        "promo_voucher_abuse",
        "fake_order_brushing",
        "velocity_card_testing",
        "merchant_buyer_courier_collusion",
    ] {
        assert!(
            seen_fraud_types.contains(expected),
            "expected fraud type '{}' to appear in generated dataset",
            expected
        );
    }
}
