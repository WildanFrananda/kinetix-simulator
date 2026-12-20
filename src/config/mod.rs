use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::domain::taxonomy::canonical_categories;
use crate::error::{SimResult, SimulatorError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioConfig {
    pub simulation: SimulationSection,
    pub calendar: CalendarSection,
    pub distributions: DistributionsSection,
    pub fraud: FraudSection,
    pub live: LiveSection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationSection {
    pub seed: u64,
    pub start_date: NaiveDate,
    pub days: u32,
    pub buyer_count: usize,
    pub merchant_count: usize,
    pub courier_count: usize,
    pub product_count: usize,
    pub base_daily_sessions: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarSection {
    pub payday_start_day: u32,
    pub payday_end_day: u32,
    pub payday_multiplier: f64,
    pub twin_date_multiplier: f64,
    pub harbolnas_11_11_multiplier: f64,
    pub harbolnas_12_12_multiplier: f64,
    pub ramadan_start_date: NaiveDate,
    pub ramadan_end_date: NaiveDate,
    pub lebaran_start_date: NaiveDate,
    pub lebaran_end_date: NaiveDate,
    pub ramadan_multiplier: f64,
    pub lebaran_drop_multiplier: f64,
    pub weekend_multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributionsSection {
    pub zipf_exponent: f64,
    pub dirichlet_alpha: f64,
    pub basket_lognormal_mu: f64,
    pub basket_lognormal_sigma: f64,
    pub hawkes_branching_ratio: f64,
    pub hawkes_decay_per_hour: f64,
    pub flash_sale_trigger_probability: f64,
    pub price_elasticity_beta: f64,
    pub courier_gps_noise_meters: f64,
    pub base_rating_intercept: f64,
    pub delay_rating_penalty: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FraudSection {
    pub account_takeover_rate: f64,
    pub promo_voucher_abuse_rate: f64,
    pub fake_order_brushing_rate: f64,
    pub velocity_card_testing_rate: f64,
    pub collusion_rate: f64,
    pub collusion_ring_count: usize,
    pub brushing_ring_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveSection {
    pub buyer_workers: usize,
    pub seller_workers: usize,
    pub courier_workers: usize,
    pub max_requests_per_second: f64,
    pub tick_interval_ms: u64,
    pub duration_seconds: u64,
    pub telemetry_batch_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AboPricingConfig {
    pub metadata: AboPricingMetadata,
    pub categories: BTreeMap<String, CategoryPricingRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AboPricingMetadata {
    pub effective_date: NaiveDate,
    pub currency: String,
    pub usd_to_idr_rate: f64,
    pub source_note: String,
    pub strip_brand_prefixes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryPricingRule {
    pub base_price_idr: i64,
    pub price_per_kg_idr: i64,
    pub fallback_weight_grams: i32,
    pub initial_stock_quantity: i32,
}

impl ScenarioConfig {
    pub fn from_path(path: &Path) -> SimResult<Self> {
        let raw = fs::read_to_string(path)?;
        let parsed: Self = toml::from_str(&raw)?;
        parsed.validate()?;
        return Ok(parsed);
    }

    pub fn validate(&self) -> SimResult<()> {
        let mut errors: Vec<String> = Vec::new();
        if self.simulation.days == 0 {
            errors.push("simulation.days must be > 0".to_string());
        }
        if self.simulation.buyer_count < 10 {
            errors.push("simulation.buyer_count must be >= 10".to_string());
        }
        if self.simulation.merchant_count == 0 {
            errors.push("simulation.merchant_count must be > 0".to_string());
        }
        if self.simulation.courier_count == 0 {
            errors.push("simulation.courier_count must be > 0".to_string());
        }
        if self.simulation.product_count < 12 {
            errors.push("simulation.product_count must be >= 12".to_string());
        }
        if self.simulation.base_daily_sessions <= 0.0
            || !self.simulation.base_daily_sessions.is_finite()
        {
            errors.push("simulation.base_daily_sessions must be finite and > 0".to_string());
        }
        if self.simulation.currency != "IDR" {
            errors.push("simulation.currency must be IDR".to_string());
        }
        if self.calendar.payday_start_day == 0 || self.calendar.payday_start_day > 31 {
            errors.push("calendar.payday_start_day must be in 1..=31".to_string());
        }
        if self.calendar.payday_end_day == 0 || self.calendar.payday_end_day > 31 {
            errors.push("calendar.payday_end_day must be in 1..=31".to_string());
        }
        if self.calendar.ramadan_end_date < self.calendar.ramadan_start_date {
            errors.push("calendar.ramadan_end_date must be >= ramadan_start_date".to_string());
        }
        if self.calendar.lebaran_end_date < self.calendar.lebaran_start_date {
            errors.push("calendar.lebaran_end_date must be >= lebaran_start_date".to_string());
        }
        if self.distributions.zipf_exponent <= 0.0 {
            errors.push("distributions.zipf_exponent must be > 0".to_string());
        }
        if self.distributions.dirichlet_alpha <= 0.0 {
            errors.push("distributions.dirichlet_alpha must be > 0".to_string());
        }
        if self.distributions.hawkes_branching_ratio < 0.0
            || self.distributions.hawkes_branching_ratio >= 1.0
        {
            errors.push("distributions.hawkes_branching_ratio must be in [0, 1)".to_string());
        }
        if self.distributions.hawkes_decay_per_hour <= 0.0 {
            errors.push("distributions.hawkes_decay_per_hour must be > 0".to_string());
        }
        let total_fraud_rate = self.fraud.account_takeover_rate
            + self.fraud.promo_voucher_abuse_rate
            + self.fraud.fake_order_brushing_rate
            + self.fraud.velocity_card_testing_rate
            + self.fraud.collusion_rate;
        if self.fraud.account_takeover_rate < 0.0
            || self.fraud.promo_voucher_abuse_rate < 0.0
            || self.fraud.fake_order_brushing_rate < 0.0
            || self.fraud.velocity_card_testing_rate < 0.0
            || self.fraud.collusion_rate < 0.0
            || total_fraud_rate >= 0.5
        {
            errors.push("fraud rates must be non-negative and sum to < 0.50".to_string());
        }
        if self.live.max_requests_per_second <= 0.0 {
            errors.push("live.max_requests_per_second must be > 0".to_string());
        }
        if !errors.is_empty() {
            return Err(SimulatorError::Config(errors.join("; ")));
        }
        return Ok(());
    }
}

impl AboPricingConfig {
    pub fn from_path(path: &Path) -> SimResult<Self> {
        let raw = fs::read_to_string(path)?;
        let parsed: Self = toml::from_str(&raw)?;
        parsed.validate()?;
        return Ok(parsed);
    }

    pub fn validate(&self) -> SimResult<()> {
        let mut errors: Vec<String> = Vec::new();
        if self.metadata.currency != "IDR" {
            errors.push("metadata.currency must be IDR".to_string());
        }
        if self.metadata.usd_to_idr_rate <= 0.0 || !self.metadata.usd_to_idr_rate.is_finite() {
            errors.push("metadata.usd_to_idr_rate must be finite and > 0".to_string());
        }
        for category in canonical_categories() {
            match self.categories.get(category.slug) {
                None => {
                    errors.push(format!(
                        "missing category pricing rule for '{}'",
                        category.slug
                    ));
                }
                Some(rule) => {
                    if rule.base_price_idr <= 0 {
                        errors.push(format!(
                            "categories.{}.base_price_idr must be > 0",
                            category.slug
                        ));
                    }
                    if rule.fallback_weight_grams <= 0 || rule.fallback_weight_grams > 1_000_000 {
                        errors.push(format!(
                            "categories.{}.fallback_weight_grams must be in 1..=1000000",
                            category.slug
                        ));
                    }
                    if rule.initial_stock_quantity <= 0 {
                        errors.push(format!(
                            "categories.{}.initial_stock_quantity must be > 0",
                            category.slug
                        ));
                    }
                }
            }
        }
        if !errors.is_empty() {
            return Err(SimulatorError::Config(errors.join("; ")));
        }
        return Ok(());
    }
}
