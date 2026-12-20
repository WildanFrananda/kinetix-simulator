use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;

use crate::config::AboPricingConfig;
use crate::error::{SimResult, SimulatorError};
use crate::importer::abo_reader::{load_abo_products, PreparedOfficialProduct};
use crate::live::gateway_client::{LabGatewayClient, ProductUpsertPayload, StockReceiptPayload};

#[derive(Debug, Clone)]
pub struct OfficialStoreImportOptions {
    pub abo_path: std::path::PathBuf,
    pub gateway_url: String,
    pub accept_self_signed_lab_tls: bool,
    pub seller_bearer: String,
    pub staff_bearer: Option<String>,
    pub merchant_principal_id: Option<String>,
    pub warehouse_bin_code: Option<String>,
    pub image_base_url: Option<String>,
    pub max_items: usize,
    pub requests_per_second: f64,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct OfficialStoreImportSummary {
    pub total_prepared: usize,
    pub created: usize,
    pub updated: usize,
    pub stock_receipts_booked: usize,
    pub skipped_unmapped_category: usize,
    pub dry_run: bool,
}

pub async fn run_official_store_import(
    pricing_path: &Path,
    opts: OfficialStoreImportOptions,
) -> SimResult<OfficialStoreImportSummary> {
    let pricing = AboPricingConfig::from_path(pricing_path)?;
    let products = load_abo_products(
        &opts.abo_path,
        &pricing,
        opts.image_base_url.as_deref(),
        opts.max_items,
    )?;

    if opts.dry_run {
        return Ok(OfficialStoreImportSummary {
            total_prepared: products.len(),
            created: 0,
            updated: 0,
            stock_receipts_booked: 0,
            skipped_unmapped_category: 0,
            dry_run: true,
        });
    }

    let client = LabGatewayClient::new(&opts.gateway_url, opts.accept_self_signed_lab_tls)?;
    let categories = client.list_categories().await?;
    let mut category_ids: HashMap<String, i64> = HashMap::new();
    for cat in categories {
        category_ids.insert(cat.slug.to_ascii_lowercase(), cat.id);
    }

    let existing_products: HashMap<String, i64> = client
        .list_my_products(&opts.seller_bearer)
        .await?
        .into_iter()
        .collect();

    let delay_ms = (1000.0 / opts.requests_per_second.max(0.5)).round() as u64;
    let effective_date = pricing
        .metadata
        .effective_date
        .format("%Y-%m-%d")
        .to_string();

    let mut created = 0_usize;
    let mut updated = 0_usize;
    let mut stock_receipts_booked = 0_usize;
    let mut skipped_unmapped_category = 0_usize;

    for product in &products {
        let Some(&category_id) = category_ids.get(&product.category_slug) else {
            skipped_unmapped_category += 1;
            continue;
        };

        let payload = to_upsert_payload(product, category_id);
        if let Some(&existing_id) = existing_products.get(&product.sku) {
            client
                .update_product(&opts.seller_bearer, existing_id, &payload)
                .await?;
            updated += 1;
        } else {
            client.create_product(&opts.seller_bearer, &payload).await?;
            created += 1;
        }

        if let (Some(ref staff_token), Some(ref merchant_id), Some(ref bin_code)) = (
            &opts.staff_bearer,
            &opts.merchant_principal_id,
            &opts.warehouse_bin_code,
        ) {
            let receipt = StockReceiptPayload {
                idempotency_key: format!("official-store:{}:{}", effective_date, product.sku),
                merchant_principal_id: merchant_id.clone(),
                bin_code: bin_code.clone(),
                sku: product.sku.clone(),
                quantity: product.initial_stock_quantity,
                note: format!("Official Store ABO import {}", effective_date),
            };
            client
                .receive_warehouse_stock(staff_token, &receipt)
                .await?;
            stock_receipts_booked += 1;
        }

        if delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        }
    }

    if created == 0 && updated == 0 && skipped_unmapped_category > 0 {
        return Err(SimulatorError::Importer(
            "all prepared ABO products were skipped because target Catalog is missing canonical Kinetix categories".to_string(),
        ));
    }

    return Ok(OfficialStoreImportSummary {
        total_prepared: products.len(),
        created,
        updated,
        stock_receipts_booked,
        skipped_unmapped_category,
        dry_run: false,
    });
}

fn to_upsert_payload(product: &PreparedOfficialProduct, category_id: i64) -> ProductUpsertPayload {
    return ProductUpsertPayload {
        sku: product.sku.clone(),
        title: product.title.clone(),
        description: product.description.clone(),
        price: format!("{}.00", product.price_idr),
        currency: "IDR".to_string(),
        image_url: product.image_url.clone(),
        weight_grams: product.weight_grams,
        category_id,
    };
}
