use std::fs::{self, File};
use std::path::Path;
use std::sync::Arc;

use arrow::array::{
    BooleanArray, Float64Array, Int32Array, Int64Array, StringArray, UInt32Array, UInt8Array,
};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;

use crate::domain::entities::{
    DailySkuDemandRecord, DeliveryRecord, FraudLabelRecord, MerchantRecord, OrderItemRecord,
    OrderRecord, PaymentRecord, ProductRecord, ReviewRecord, SessionRecord, SimulationDataset,
    UserRecord,
};
use crate::error::SimResult;

pub fn write_all_parquet(dataset: &SimulationDataset, output_dir: &Path) -> SimResult<Vec<String>> {
    fs::create_dir_all(output_dir)?;
    let mut written: Vec<String> = Vec::new();

    write_users(&dataset.users, &output_dir.join("users.parquet"))?;
    written.push("users.parquet".to_string());

    write_merchants(&dataset.merchants, &output_dir.join("merchants.parquet"))?;
    written.push("merchants.parquet".to_string());

    write_products(&dataset.products, &output_dir.join("products.parquet"))?;
    written.push("products.parquet".to_string());

    write_sessions(&dataset.sessions, &output_dir.join("sessions.parquet"))?;
    written.push("sessions.parquet".to_string());

    write_orders(&dataset.orders, &output_dir.join("orders.parquet"))?;
    written.push("orders.parquet".to_string());

    write_order_items(
        &dataset.order_items,
        &output_dir.join("order_items.parquet"),
    )?;
    written.push("order_items.parquet".to_string());

    write_payments(&dataset.payments, &output_dir.join("payments.parquet"))?;
    written.push("payments.parquet".to_string());

    write_deliveries(&dataset.deliveries, &output_dir.join("deliveries.parquet"))?;
    written.push("deliveries.parquet".to_string());

    write_reviews(&dataset.reviews, &output_dir.join("reviews.parquet"))?;
    written.push("reviews.parquet".to_string());

    write_fraud_labels(
        &dataset.fraud_labels,
        &output_dir.join("fraud_labels.parquet"),
    )?;
    written.push("fraud_labels.parquet".to_string());

    write_daily_sku_demand(
        &dataset.daily_sku_demand,
        &output_dir.join("daily_sku_demand.parquet"),
    )?;
    written.push("daily_sku_demand.parquet".to_string());

    return Ok(written);
}

fn write_batch(path: &Path, batch: RecordBatch) -> SimResult<()> {
    let file = File::create(path)?;
    let props = WriterProperties::builder()
        .set_compression(Compression::ZSTD(Default::default()))
        .build();
    let mut writer = ArrowWriter::try_new(file, batch.schema(), Some(props))?;
    writer.write(&batch)?;
    writer.close()?;
    return Ok(());
}

fn write_users(rows: &[UserRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("principal_id", DataType::Utf8, false),
        Field::new("city", DataType::Utf8, false),
        Field::new("province", DataType::Utf8, false),
        Field::new("timezone", DataType::Utf8, false),
        Field::new("latitude", DataType::Float64, false),
        Field::new("longitude", DataType::Float64, false),
        Field::new("dominant_category", DataType::Utf8, false),
        Field::new("price_sensitivity", DataType::Float64, false),
        Field::new("device_fingerprint", DataType::Utf8, false),
        Field::new("created_at", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.city.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.province.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.timezone.as_str()),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.latitude),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.longitude),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.dominant_category.as_str()),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.price_sensitivity),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.device_fingerprint.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.created_at.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_merchants(rows: &[MerchantRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("merchant_principal_id", DataType::Utf8, false),
        Field::new("store_name", DataType::Utf8, false),
        Field::new("store_type", DataType::Utf8, false),
        Field::new("city", DataType::Utf8, false),
        Field::new("province", DataType::Utf8, false),
        Field::new("latitude", DataType::Float64, false),
        Field::new("longitude", DataType::Float64, false),
        Field::new("primary_category", DataType::Utf8, false),
        Field::new("created_at", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.merchant_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.store_name.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.store_type.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.city.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.province.as_str()),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.latitude),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.longitude),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.primary_category.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.created_at.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_products(rows: &[ProductRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("sku", DataType::Utf8, false),
        Field::new("merchant_principal_id", DataType::Utf8, false),
        Field::new("title", DataType::Utf8, false),
        Field::new("category_slug", DataType::Utf8, false),
        Field::new("category_id", DataType::UInt8, false),
        Field::new("base_price_idr", DataType::Int64, false),
        Field::new("weight_grams", DataType::Int32, false),
        Field::new("zipf_rank", DataType::UInt32, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.sku.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.merchant_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.title.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.category_slug.as_str()),
            )),
            Arc::new(UInt8Array::from_iter_values(
                rows.iter().map(|r| return r.category_id),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.base_price_idr),
            )),
            Arc::new(Int32Array::from_iter_values(
                rows.iter().map(|r| return r.weight_grams),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.zipf_rank),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_sessions(rows: &[SessionRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("session_id", DataType::Utf8, false),
        Field::new("buyer_principal_id", DataType::Utf8, false),
        Field::new("started_at", DataType::Utf8, false),
        Field::new("duration_seconds", DataType::UInt32, false),
        Field::new("calendar_regime", DataType::Utf8, false),
        Field::new("is_flash_sale_burst", DataType::Boolean, false),
        Field::new("states_path", DataType::Utf8, false),
        Field::new("converted", DataType::Boolean, false),
        Field::new("device_fingerprint", DataType::Utf8, false),
        Field::new("city", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.session_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.buyer_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.started_at.as_str()),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.duration_seconds),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.calendar_regime.as_str()),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_flash_sale_burst)),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.states_path.as_str()),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.converted)),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.device_fingerprint.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.city.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_orders(rows: &[OrderRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("order_id", DataType::Utf8, false),
        Field::new("session_id", DataType::Utf8, false),
        Field::new("buyer_principal_id", DataType::Utf8, false),
        Field::new("merchant_principal_id", DataType::Utf8, false),
        Field::new("created_at", DataType::Utf8, false),
        Field::new("order_date", DataType::Utf8, false),
        Field::new("status", DataType::Utf8, false),
        Field::new("calendar_regime", DataType::Utf8, false),
        Field::new("is_flash_sale", DataType::Boolean, false),
        Field::new("subtotal_idr", DataType::Int64, false),
        Field::new("discount_idr", DataType::Int64, false),
        Field::new("shipping_fee_idr", DataType::Int64, false),
        Field::new("final_total_idr", DataType::Int64, false),
        Field::new("item_count", DataType::UInt32, false),
        Field::new("voucher_code", DataType::Utf8, false),
        Field::new("buyer_city", DataType::Utf8, false),
        Field::new("merchant_city", DataType::Utf8, false),
        Field::new("is_fraud", DataType::Boolean, false),
        Field::new("fraud_type", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.session_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.buyer_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.merchant_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.created_at.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_date.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.status.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.calendar_regime.as_str()),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_flash_sale)),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.subtotal_idr),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.discount_idr),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.shipping_fee_idr),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.final_total_idr),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.item_count),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.voucher_code.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.buyer_city.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.merchant_city.as_str()),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_fraud)),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.fraud_type.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_order_items(rows: &[OrderItemRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("order_id", DataType::Utf8, false),
        Field::new("line_index", DataType::UInt32, false),
        Field::new("sku", DataType::Utf8, false),
        Field::new("category_slug", DataType::Utf8, false),
        Field::new("quantity", DataType::UInt32, false),
        Field::new("unit_price_idr", DataType::Int64, false),
        Field::new("line_total_idr", DataType::Int64, false),
        Field::new("weight_grams", DataType::Int32, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_id.as_str()),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.line_index),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.sku.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.category_slug.as_str()),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.quantity),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.unit_price_idr),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.line_total_idr),
            )),
            Arc::new(Int32Array::from_iter_values(
                rows.iter().map(|r| return r.weight_grams),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_payments(rows: &[PaymentRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("payment_id", DataType::Utf8, false),
        Field::new("order_id", DataType::Utf8, false),
        Field::new("buyer_principal_id", DataType::Utf8, false),
        Field::new("occurred_at", DataType::Utf8, false),
        Field::new("method", DataType::Utf8, false),
        Field::new("amount_idr", DataType::Int64, false),
        Field::new("status", DataType::Utf8, false),
        Field::new("attempt_count", DataType::UInt32, false),
        Field::new("device_fingerprint", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.payment_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.buyer_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.occurred_at.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.method.as_str()),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.amount_idr),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.status.as_str()),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.attempt_count),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.device_fingerprint.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_deliveries(rows: &[DeliveryRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("delivery_id", DataType::Utf8, false),
        Field::new("order_id", DataType::Utf8, false),
        Field::new("courier_principal_id", DataType::Utf8, false),
        Field::new("dispatched_at", DataType::Utf8, false),
        Field::new("delivered_at", DataType::Utf8, false),
        Field::new("distance_km", DataType::Float64, false),
        Field::new("duration_minutes", DataType::UInt32, false),
        Field::new("expected_minutes", DataType::UInt32, false),
        Field::new("weather_traffic_multiplier", DataType::Float64, false),
        Field::new("final_gps_lat", DataType::Float64, false),
        Field::new("final_gps_lon", DataType::Float64, false),
        Field::new("gps_ping_count", DataType::UInt32, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.delivery_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.courier_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.dispatched_at.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.delivered_at.as_str()),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.distance_km),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.duration_minutes),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.expected_minutes),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.weather_traffic_multiplier),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.final_gps_lat),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.final_gps_lon),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.gps_ping_count),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_reviews(rows: &[ReviewRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("review_id", DataType::Utf8, false),
        Field::new("order_id", DataType::Utf8, false),
        Field::new("sku", DataType::Utf8, false),
        Field::new("buyer_principal_id", DataType::Utf8, false),
        Field::new("created_at", DataType::Utf8, false),
        Field::new("rating", DataType::UInt8, false),
        Field::new("sentiment_bucket", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.review_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.sku.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.buyer_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.created_at.as_str()),
            )),
            Arc::new(UInt8Array::from_iter_values(
                rows.iter().map(|r| return r.rating),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.sentiment_bucket.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_fraud_labels(rows: &[FraudLabelRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("order_id", DataType::Utf8, false),
        Field::new("buyer_principal_id", DataType::Utf8, false),
        Field::new("merchant_principal_id", DataType::Utf8, false),
        Field::new("courier_principal_id", DataType::Utf8, false),
        Field::new("occurred_at", DataType::Utf8, false),
        Field::new("is_fraud", DataType::Boolean, false),
        Field::new("fraud_type", DataType::Utf8, false),
        Field::new("fraud_ring_id", DataType::Utf8, false),
        Field::new("signal_reason", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.order_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.buyer_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.merchant_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.courier_principal_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.occurred_at.as_str()),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_fraud)),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.fraud_type.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.fraud_ring_id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.signal_reason.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}

fn write_daily_sku_demand(rows: &[DailySkuDemandRecord], path: &Path) -> SimResult<()> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("date", DataType::Utf8, false),
        Field::new("sku", DataType::Utf8, false),
        Field::new("category_slug", DataType::Utf8, false),
        Field::new("category_id", DataType::UInt8, false),
        Field::new("merchant_principal_id", DataType::Utf8, false),
        Field::new("units_sold", DataType::UInt32, false),
        Field::new("order_count", DataType::UInt32, false),
        Field::new("gross_revenue_idr", DataType::Int64, false),
        Field::new("avg_unit_price_idr", DataType::Float64, false),
        Field::new("avg_discount_ratio", DataType::Float64, false),
        Field::new("is_flash_sale_day", DataType::Boolean, false),
        Field::new("is_payday", DataType::Boolean, false),
        Field::new("is_twin_date", DataType::Boolean, false),
        Field::new("is_harbolnas", DataType::Boolean, false),
        Field::new("is_ramadan", DataType::Boolean, false),
        Field::new("is_lebaran", DataType::Boolean, false),
        Field::new("is_weekend", DataType::Boolean, false),
        Field::new("day_of_week", DataType::UInt8, false),
        Field::new("calendar_regime", DataType::Utf8, false),
    ]));
    let batch = RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.date.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.sku.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.category_slug.as_str()),
            )),
            Arc::new(UInt8Array::from_iter_values(
                rows.iter().map(|r| return r.category_id),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.merchant_principal_id.as_str()),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.units_sold),
            )),
            Arc::new(UInt32Array::from_iter_values(
                rows.iter().map(|r| return r.order_count),
            )),
            Arc::new(Int64Array::from_iter_values(
                rows.iter().map(|r| return r.gross_revenue_idr),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.avg_unit_price_idr),
            )),
            Arc::new(Float64Array::from_iter_values(
                rows.iter().map(|r| return r.avg_discount_ratio),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_flash_sale_day)),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_payday)),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_twin_date)),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_harbolnas)),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_ramadan)),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_lebaran)),
            )),
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| return Some(r.is_weekend)),
            )),
            Arc::new(UInt8Array::from_iter_values(
                rows.iter().map(|r| return r.day_of_week),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| return r.calendar_regime.as_str()),
            )),
        ],
    )?;
    return write_batch(path, batch);
}
