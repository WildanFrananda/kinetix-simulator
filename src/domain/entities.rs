use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub principal_id: String,
    pub city: String,
    pub province: String,
    pub timezone: String,
    pub latitude: f64,
    pub longitude: f64,
    pub dominant_category: String,
    pub price_sensitivity: f64,
    pub device_fingerprint: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerchantRecord {
    pub merchant_principal_id: String,
    pub store_name: String,
    pub store_type: String,
    pub city: String,
    pub province: String,
    pub latitude: f64,
    pub longitude: f64,
    pub primary_category: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductRecord {
    pub sku: String,
    pub merchant_principal_id: String,
    pub title: String,
    pub category_slug: String,
    pub category_id: u8,
    pub base_price_idr: i64,
    pub weight_grams: i32,
    pub zipf_rank: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub session_id: String,
    pub buyer_principal_id: String,
    pub started_at: String,
    pub duration_seconds: u32,
    pub calendar_regime: String,
    pub is_flash_sale_burst: bool,
    pub states_path: String,
    pub converted: bool,
    pub device_fingerprint: String,
    pub city: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderRecord {
    pub order_id: String,
    pub session_id: String,
    pub buyer_principal_id: String,
    pub merchant_principal_id: String,
    pub created_at: String,
    pub order_date: String,
    pub status: String,
    pub calendar_regime: String,
    pub is_flash_sale: bool,
    pub subtotal_idr: i64,
    pub discount_idr: i64,
    pub shipping_fee_idr: i64,
    pub final_total_idr: i64,
    pub item_count: u32,
    pub voucher_code: String,
    pub buyer_city: String,
    pub merchant_city: String,
    pub is_fraud: bool,
    pub fraud_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItemRecord {
    pub order_id: String,
    pub line_index: u32,
    pub sku: String,
    pub category_slug: String,
    pub quantity: u32,
    pub unit_price_idr: i64,
    pub line_total_idr: i64,
    pub weight_grams: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRecord {
    pub payment_id: String,
    pub order_id: String,
    pub buyer_principal_id: String,
    pub occurred_at: String,
    pub method: String,
    pub amount_idr: i64,
    pub status: String,
    pub attempt_count: u32,
    pub device_fingerprint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryRecord {
    pub delivery_id: String,
    pub order_id: String,
    pub courier_principal_id: String,
    pub dispatched_at: String,
    pub delivered_at: String,
    pub distance_km: f64,
    pub duration_minutes: u32,
    pub expected_minutes: u32,
    pub weather_traffic_multiplier: f64,
    pub final_gps_lat: f64,
    pub final_gps_lon: f64,
    pub gps_ping_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewRecord {
    pub review_id: String,
    pub order_id: String,
    pub sku: String,
    pub buyer_principal_id: String,
    pub created_at: String,
    pub rating: u8,
    pub sentiment_bucket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FraudLabelRecord {
    pub order_id: String,
    pub buyer_principal_id: String,
    pub merchant_principal_id: String,
    pub courier_principal_id: String,
    pub occurred_at: String,
    pub is_fraud: bool,
    pub fraud_type: String,
    pub fraud_ring_id: String,
    pub signal_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailySkuDemandRecord {
    pub date: String,
    pub sku: String,
    pub category_slug: String,
    pub category_id: u8,
    pub merchant_principal_id: String,
    pub units_sold: u32,
    pub order_count: u32,
    pub gross_revenue_idr: i64,
    pub avg_unit_price_idr: f64,
    pub avg_discount_ratio: f64,
    pub is_flash_sale_day: bool,
    pub is_payday: bool,
    pub is_twin_date: bool,
    pub is_harbolnas: bool,
    pub is_ramadan: bool,
    pub is_lebaran: bool,
    pub is_weekend: bool,
    pub day_of_week: u8,
    pub calendar_regime: String,
}

#[derive(Debug, Clone)]
pub struct SimulationDataset {
    pub seed: u64,
    pub users: Vec<UserRecord>,
    pub merchants: Vec<MerchantRecord>,
    pub products: Vec<ProductRecord>,
    pub sessions: Vec<SessionRecord>,
    pub orders: Vec<OrderRecord>,
    pub order_items: Vec<OrderItemRecord>,
    pub payments: Vec<PaymentRecord>,
    pub deliveries: Vec<DeliveryRecord>,
    pub reviews: Vec<ReviewRecord>,
    pub fraud_labels: Vec<FraudLabelRecord>,
    pub daily_sku_demand: Vec<DailySkuDemandRecord>,
}
