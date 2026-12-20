use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::config::FraudSection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FraudType {
    None,
    AccountTakeover,
    PromoVoucherAbuse,
    FakeOrderBrushing,
    VelocityCardTesting,
    MerchantBuyerCourierCollusion,
}

impl FraudType {
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::None => "none",
            Self::AccountTakeover => "account_takeover",
            Self::PromoVoucherAbuse => "promo_voucher_abuse",
            Self::FakeOrderBrushing => "fake_order_brushing",
            Self::VelocityCardTesting => "velocity_card_testing",
            Self::MerchantBuyerCourierCollusion => "merchant_buyer_courier_collusion",
        };
    }

    pub fn is_fraud(self) -> bool {
        return self != Self::None;
    }
}

#[derive(Debug, Clone)]
pub struct FraudInjectionDecision {
    pub fraud_type: FraudType,
    pub fraud_ring_id: Option<String>,
    pub signal_reason: String,
    pub override_buyer_index: Option<usize>,
    pub override_merchant_index: Option<usize>,
    pub override_courier_index: Option<usize>,
    pub force_high_value_electronics: bool,
    pub force_voucher_stack: bool,
    pub force_small_probe_amount: bool,
    pub force_instant_delivery_minutes: Option<u32>,
    pub force_five_star_review: bool,
    pub payment_declined_burst: bool,
}

impl FraudInjectionDecision {
    pub fn clean() -> Self {
        return Self {
            fraud_type: FraudType::None,
            fraud_ring_id: None,
            signal_reason: "legitimate_transaction".to_string(),
            override_buyer_index: None,
            override_merchant_index: None,
            override_courier_index: None,
            force_high_value_electronics: false,
            force_voucher_stack: false,
            force_small_probe_amount: false,
            force_instant_delivery_minutes: None,
            force_five_star_review: false,
            payment_declined_burst: false,
        };
    }
}

#[derive(Debug, Clone)]
pub struct FraudRingDirectory {
    pub collusion_rings: Vec<(String, usize, usize, usize)>,
    pub brushing_rings: Vec<(String, usize, Vec<usize>)>,
}

impl FraudRingDirectory {
    pub fn build(
        rng: &mut ChaCha8Rng,
        cfg: &FraudSection,
        buyer_count: usize,
        merchant_count: usize,
        courier_count: usize,
    ) -> Self {
        let mut collusion_rings = Vec::new();
        for idx in 0..cfg.collusion_ring_count.max(1) {
            let ring_id = format!("RING-COLL-{:03}", idx + 1);
            let merchant_idx = rng.gen_range(0..merchant_count);
            let buyer_idx = rng.gen_range(0..buyer_count);
            let courier_idx = rng.gen_range(0..courier_count);
            collusion_rings.push((ring_id, merchant_idx, buyer_idx, courier_idx));
        }

        let mut brushing_rings = Vec::new();
        for idx in 0..cfg.brushing_ring_count.max(1) {
            let ring_id = format!("RING-BRUSH-{:03}", idx + 1);
            let merchant_idx = rng.gen_range(0..merchant_count);
            let sockpuppet_count = 4.min(buyer_count);
            let mut buyers = Vec::with_capacity(sockpuppet_count);
            for _ in 0..sockpuppet_count {
                buyers.push(rng.gen_range(0..buyer_count));
            }
            brushing_rings.push((ring_id, merchant_idx, buyers));
        }

        return Self {
            collusion_rings,
            brushing_rings,
        };
    }

    pub fn decide(&self, rng: &mut ChaCha8Rng, cfg: &FraudSection) -> FraudInjectionDecision {
        let u = rng.gen::<f64>();
        let mut threshold = cfg.account_takeover_rate;
        if u < threshold {
            return FraudInjectionDecision {
                fraud_type: FraudType::AccountTakeover,
                fraud_ring_id: Some(format!("RING-ATO-{:03}", rng.gen_range(1..=12))),
                signal_reason: "new_device_city_mismatch_high_value_rush_checkout".to_string(),
                override_buyer_index: None,
                override_merchant_index: None,
                override_courier_index: None,
                force_high_value_electronics: true,
                force_voucher_stack: false,
                force_small_probe_amount: false,
                force_instant_delivery_minutes: None,
                force_five_star_review: false,
                payment_declined_burst: false,
            };
        }

        threshold += cfg.promo_voucher_abuse_rate;
        if u < threshold {
            return FraudInjectionDecision {
                fraud_type: FraudType::PromoVoucherAbuse,
                fraud_ring_id: Some(format!("RING-PROMO-{:03}", rng.gen_range(1..=16))),
                signal_reason: "multi_account_shared_device_first_order_voucher_farming"
                    .to_string(),
                override_buyer_index: None,
                override_merchant_index: None,
                override_courier_index: None,
                force_high_value_electronics: false,
                force_voucher_stack: true,
                force_small_probe_amount: false,
                force_instant_delivery_minutes: None,
                force_five_star_review: false,
                payment_declined_burst: false,
            };
        }

        threshold += cfg.fake_order_brushing_rate;
        if u < threshold {
            let ring_idx = rng.gen_range(0..self.brushing_rings.len());
            let (ring_id, merchant_idx, buyers) = &self.brushing_rings[ring_idx];
            let buyer_idx = buyers[rng.gen_range(0..buyers.len())];
            return FraudInjectionDecision {
                fraud_type: FraudType::FakeOrderBrushing,
                fraud_ring_id: Some(ring_id.clone()),
                signal_reason: "low_weight_zero_transit_sockpuppet_five_star_review_ring"
                    .to_string(),
                override_buyer_index: Some(buyer_idx),
                override_merchant_index: Some(*merchant_idx),
                override_courier_index: None,
                force_high_value_electronics: false,
                force_voucher_stack: false,
                force_small_probe_amount: false,
                force_instant_delivery_minutes: Some(rng.gen_range(8..=22)),
                force_five_star_review: true,
                payment_declined_burst: false,
            };
        }

        threshold += cfg.velocity_card_testing_rate;
        if u < threshold {
            return FraudInjectionDecision {
                fraud_type: FraudType::VelocityCardTesting,
                fraud_ring_id: Some(format!("RING-CARD-{:03}", rng.gen_range(1..=10))),
                signal_reason: "rapid_low_value_probes_repeated_payment_declines".to_string(),
                override_buyer_index: None,
                override_merchant_index: None,
                override_courier_index: None,
                force_high_value_electronics: false,
                force_voucher_stack: false,
                force_small_probe_amount: true,
                force_instant_delivery_minutes: None,
                force_five_star_review: false,
                payment_declined_burst: true,
            };
        }

        threshold += cfg.collusion_rate;
        if u < threshold {
            let ring_idx = rng.gen_range(0..self.collusion_rings.len());
            let (ring_id, merchant_idx, buyer_idx, courier_idx) = &self.collusion_rings[ring_idx];
            return FraudInjectionDecision {
                fraud_type: FraudType::MerchantBuyerCourierCollusion,
                fraud_ring_id: Some(ring_id.clone()),
                signal_reason: "closed_triad_subsidy_extraction_abnormal_gps_teleport".to_string(),
                override_buyer_index: Some(*buyer_idx),
                override_merchant_index: Some(*merchant_idx),
                override_courier_index: Some(*courier_idx),
                force_high_value_electronics: false,
                force_voucher_stack: true,
                force_small_probe_amount: false,
                force_instant_delivery_minutes: Some(rng.gen_range(5..=14)),
                force_five_star_review: true,
                payment_declined_burst: false,
            };
        }

        return FraudInjectionDecision::clean();
    }
}
