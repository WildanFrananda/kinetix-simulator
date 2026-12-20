use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use serde::Deserialize;

use crate::config::AboPricingConfig;
use crate::domain::taxonomy::{map_abo_product_type, strip_brand_tokens};
use crate::error::{SimResult, SimulatorError};

#[derive(Debug, Clone)]
pub struct PreparedOfficialProduct {
    pub sku: String,
    pub item_id: String,
    pub title: String,
    pub description: String,
    pub category_slug: String,
    pub price_idr: i64,
    pub weight_grams: i32,
    pub initial_stock_quantity: i32,
    pub image_url: String,
}

#[derive(Debug, Deserialize)]
struct RawAboListing {
    item_id: Option<String>,
    item_name: Option<Vec<RawLocalizedText>>,
    brand: Option<Vec<RawLocalizedText>>,
    bullet_point: Option<Vec<RawLocalizedText>>,
    product_type: Option<Vec<RawTypedValue>>,
    item_weight: Option<Vec<RawWeightEntry>>,
    main_image_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawLocalizedText {
    language_tag: Option<String>,
    value: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawTypedValue {
    value: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawWeightEntry {
    normalized_value: Option<RawNormalizedWeight>,
    value: Option<f64>,
    unit: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawNormalizedWeight {
    value: Option<f64>,
    unit: Option<String>,
}

pub fn collect_abo_listing_files(path: &Path) -> SimResult<Vec<PathBuf>> {
    if path.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if !path.is_dir() {
        return Err(SimulatorError::Importer(format!(
            "ABO path '{}' does not exist",
            path.display()
        )));
    }
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let p = entry.path();
        if p.is_file() {
            let name = p
                .file_name()
                .and_then(|s| return s.to_str())
                .unwrap_or_default();
            if name.ends_with(".json") || name.ends_with(".jsonl") || name.ends_with(".json.gz") {
                files.push(p);
            }
        }
    }
    files.sort();
    return Ok(files);
}

pub fn load_abo_products(
    abo_path: &Path,
    pricing: &AboPricingConfig,
    image_base_url: Option<&str>,
    max_items: usize,
) -> SimResult<Vec<PreparedOfficialProduct>> {
    let files = collect_abo_listing_files(abo_path)?;
    if files.is_empty() {
        return Err(SimulatorError::Importer(format!(
            "no ABO listing files found in '{}'",
            abo_path.display()
        )));
    }

    let mut prepared: Vec<PreparedOfficialProduct> = Vec::new();
    for file_path in files {
        if prepared.len() >= max_items {
            break;
        }
        let reader: Box<dyn BufRead> = if file_path
            .file_name()
            .and_then(|s| return s.to_str())
            .unwrap_or_default()
            .ends_with(".gz")
        {
            let file = File::open(&file_path)?;
            Box::new(BufReader::new(GzDecoder::new(file)))
        } else {
            let file = File::open(&file_path)?;
            Box::new(BufReader::new(file))
        };

        for line_result in reader.lines() {
            if prepared.len() >= max_items {
                break;
            }
            let line = line_result?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let raw: RawAboListing = match serde_json::from_str(trimmed) {
                Ok(parsed) => parsed,
                Err(_) => continue,
            };
            if let Some(item) = transform_listing(raw, pricing, image_base_url) {
                prepared.push(item);
            }
        }
    }

    return Ok(prepared);
}

fn transform_listing(
    raw: RawAboListing,
    pricing: &AboPricingConfig,
    image_base_url: Option<&str>,
) -> Option<PreparedOfficialProduct> {
    let raw_id = raw.item_id?.trim().to_string();
    if raw_id.is_empty() {
        return None;
    }
    let clean_id: String = raw_id
        .chars()
        .filter(|c| return c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(56)
        .collect();
    if clean_id.is_empty() {
        return None;
    }
    let sku = format!("KXO-{}", clean_id);

    let product_type = raw
        .product_type
        .as_deref()
        .and_then(|vals| return vals.first())
        .and_then(|v| return v.value.as_deref())?;
    let category_slug = map_abo_product_type(product_type)?;
    let rule = pricing.categories.get(category_slug)?;

    let raw_title = pick_preferred_text(raw.item_name.as_deref())?;
    let brand_value = pick_preferred_text(raw.brand.as_deref());
    let title = strip_brand_tokens(
        &raw_title,
        &pricing.metadata.strip_brand_prefixes,
        brand_value.as_deref(),
    );
    if title.is_empty() {
        return None;
    }

    let description = build_description(
        raw.bullet_point.as_deref(),
        &pricing
            .metadata
            .effective_date
            .format("%Y-%m-%d")
            .to_string(),
    );

    let weight_grams = extract_weight_grams(raw.item_weight.as_deref())
        .unwrap_or(rule.fallback_weight_grams)
        .clamp(1, 1_000_000);

    let weight_kg = (weight_grams as f64) / 1000.0;
    let raw_price = (rule.base_price_idr as f64) + (rule.price_per_kg_idr as f64) * weight_kg;
    let price_idr = ((raw_price / 1000.0).round() as i64 * 1000).max(10_000);

    let image_url = match (image_base_url, raw.main_image_id.as_deref()) {
        (Some(base), Some(img_id)) if !base.trim().is_empty() && !img_id.trim().is_empty() => {
            let trimmed_base = base.trim_end_matches('/');
            let url = format!("{}/{}.jpg", trimmed_base, img_id.trim());
            if url.len() <= 200 {
                url
            } else {
                String::new()
            }
        }
        _ => String::new(),
    };

    return Some(PreparedOfficialProduct {
        sku,
        item_id: clean_id,
        title,
        description,
        category_slug: category_slug.to_string(),
        price_idr,
        weight_grams,
        initial_stock_quantity: rule.initial_stock_quantity,
        image_url,
    });
}

fn pick_preferred_text(entries: Option<&[RawLocalizedText]>) -> Option<String> {
    let list = entries?;
    for lang in ["id_ID", "en_US", "en_GB", "en_IN"] {
        for item in list {
            if item.language_tag.as_deref() == Some(lang) {
                if let Some(text) = item.value.as_deref() {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                }
            }
        }
    }
    for item in list {
        if let Some(text) = item.value.as_deref() {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    return None;
}

fn build_description(bullets: Option<&[RawLocalizedText]>, effective_date: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(list) = bullets {
        for item in list.iter().take(4) {
            if let Some(val) = item.value.as_deref() {
                let trimmed = val.trim();
                if !trimmed.is_empty() {
                    parts.push(trimmed.to_string());
                }
            }
        }
    }
    parts.push(format!(
        "Kinetix Official Store demonstration catalogue item adapted from Amazon Berkeley Objects (CC BY 4.0, pricing table {}).",
        effective_date
    ));
    return parts.join(" | ");
}

fn extract_weight_grams(entries: Option<&[RawWeightEntry]>) -> Option<i32> {
    let list = entries?;
    for entry in list {
        if let Some(norm) = &entry.normalized_value {
            if let (Some(val), Some(unit)) = (norm.value, norm.unit.as_deref()) {
                if let Some(grams) = convert_to_grams(val, unit) {
                    return Some(grams);
                }
            }
        }
        if let (Some(val), Some(unit)) = (entry.value, entry.unit.as_deref()) {
            if let Some(grams) = convert_to_grams(val, unit) {
                return Some(grams);
            }
        }
    }
    return None;
}

fn convert_to_grams(value: f64, unit: &str) -> Option<i32> {
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    let normalized = unit.trim().to_ascii_lowercase();
    let grams = match normalized.as_str() {
        "grams" | "gram" | "g" => value,
        "kilograms" | "kilogram" | "kg" => value * 1000.0,
        "milligrams" | "mg" => value / 1000.0,
        "pounds" | "pound" | "lb" | "lbs" => value * 453.59237,
        "hundredths_pounds" | "hundredths pounds" => value * 4.5359237,
        "ounces" | "ounce" | "oz" => value * 28.349523,
        _ => return None,
    };
    let rounded = grams.round() as i32;
    if rounded <= 0 || rounded > 1_000_000 {
        return None;
    }
    return Some(rounded);
}
