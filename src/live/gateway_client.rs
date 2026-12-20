use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::error::{SimResult, SimulatorError};
use crate::live::lab_guard::LabHostGuard;

#[derive(Debug, Clone)]
pub struct LabGatewayClient {
    base_url: Url,
    http: Client,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProductUpsertPayload {
    pub sku: String,
    pub title: String,
    pub description: String,
    pub price: String,
    pub currency: String,
    pub image_url: String,
    pub weight_grams: i32,
    pub category_id: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StockReceiptPayload {
    pub idempotency_key: String,
    pub merchant_principal_id: String,
    pub bin_code: String,
    pub sku: String,
    pub quantity: i32,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CategoryItem {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthTokenResponse {
    pub access_token: Option<String>,
    pub token: Option<String>,
}

impl AuthTokenResponse {
    pub fn bearer(&self) -> Option<&str> {
        if let Some(tok) = self.access_token.as_deref() {
            if !tok.is_empty() {
                return Some(tok);
            }
        }
        if let Some(tok) = self.token.as_deref() {
            if !tok.is_empty() {
                return Some(tok);
            }
        }
        return None;
    }
}

impl LabGatewayClient {
    pub fn new(raw_base_url: &str, accept_self_signed_lab_tls: bool) -> SimResult<Self> {
        let base_url = LabHostGuard::validate_url(raw_base_url)?;
        let http = Client::builder()
            .cookie_store(true)
            .timeout(Duration::from_secs(15))
            .danger_accept_invalid_certs(accept_self_signed_lab_tls)
            .build()?;
        return Ok(Self { base_url, http });
    }

    pub fn base_url(&self) -> &Url {
        return &self.base_url;
    }

    pub async fn health(&self) -> SimResult<u16> {
        let url = self.join("/health")?;
        let resp = self.http.get(url).send().await?;
        return Ok(resp.status().as_u16());
    }

    pub async fn login(&self, email: &str, password: &str) -> SimResult<String> {
        let url = self.join("/api/v1/auth/login")?;
        let resp = self
            .http
            .post(url.clone())
            .json(&serde_json::json!({
                "email": email,
                "password": password
            }))
            .send()
            .await?;
        let status = resp.status().as_u16();
        let text = resp.text().await?;
        if status >= 400 {
            return Err(SimulatorError::Api {
                status,
                endpoint: url.to_string(),
                body: text,
            });
        }
        let parsed: AuthTokenResponse = serde_json::from_str(&text)?;
        return parsed
            .bearer()
            .map(|s| return s.to_string())
            .ok_or_else(|| {
                return SimulatorError::Api {
                    status,
                    endpoint: url.to_string(),
                    body: "login response missing access_token".to_string(),
                };
            });
    }

    pub async fn search_products(&self, query: &str, bearer: Option<&str>) -> SimResult<u16> {
        let mut url = self.join("/api/v1/products/search")?;
        url.query_pairs_mut().append_pair("q", query);
        let mut req = self.http.get(url);
        if let Some(token) = bearer {
            req = req.headers(bearer_headers(token)?);
        }
        let resp = req.send().await?;
        return Ok(resp.status().as_u16());
    }

    pub async fn list_categories(&self) -> SimResult<Vec<CategoryItem>> {
        let url = self.join("/api/v1/categories")?;
        let resp = self.http.get(url.clone()).send().await?;
        let status = resp.status().as_u16();
        let body = resp.text().await?;
        if status >= 400 {
            return Err(SimulatorError::Api {
                status,
                endpoint: url.to_string(),
                body,
            });
        }
        let val: Value = serde_json::from_str(&body)?;
        let items_val = if val.is_array() {
            val
        } else if let Some(arr) = val.get("categories") {
            arr.clone()
        } else if let Some(arr) = val.get("results") {
            arr.clone()
        } else if let Some(arr) = val.get("data") {
            arr.clone()
        } else {
            Value::Array(Vec::new())
        };
        let categories: Vec<CategoryItem> = serde_json::from_value(items_val)?;
        return Ok(categories);
    }

    pub async fn list_my_products(&self, bearer: &str) -> SimResult<Vec<(String, i64)>> {
        let url = self.join("/api/v1/products/mine")?;
        let resp = self
            .http
            .get(url.clone())
            .headers(bearer_headers(bearer)?)
            .send()
            .await?;
        let status = resp.status().as_u16();
        let body = resp.text().await?;
        if status >= 400 {
            return Err(SimulatorError::Api {
                status,
                endpoint: url.to_string(),
                body,
            });
        }
        let val: Value = serde_json::from_str(&body)?;
        let items = val
            .as_array()
            .or_else(|| return val.get("products").and_then(|v| return v.as_array()))
            .or_else(|| return val.get("results").and_then(|v| return v.as_array()))
            .or_else(|| return val.get("data").and_then(|v| return v.as_array()));
        let mut pairs: Vec<(String, i64)> = Vec::new();
        if let Some(arr) = items {
            for item in arr {
                let sku = item.get("sku").and_then(|v| return v.as_str());
                let id = item.get("id").and_then(|v| return v.as_i64());
                if let (Some(sku_str), Some(id_val)) = (sku, id) {
                    pairs.push((sku_str.to_string(), id_val));
                }
            }
        }
        return Ok(pairs);
    }

    pub async fn create_product(
        &self,
        bearer: &str,
        payload: &ProductUpsertPayload,
    ) -> SimResult<u16> {
        let url = self.join("/api/v1/products/create")?;
        let resp = self
            .http
            .post(url.clone())
            .headers(bearer_headers(bearer)?)
            .json(payload)
            .send()
            .await?;
        let status = resp.status().as_u16();
        if status >= 400 {
            let body = resp.text().await?;
            return Err(SimulatorError::Api {
                status,
                endpoint: url.to_string(),
                body,
            });
        }
        return Ok(status);
    }

    pub async fn update_product(
        &self,
        bearer: &str,
        product_id: i64,
        payload: &ProductUpsertPayload,
    ) -> SimResult<u16> {
        let path = format!("/api/v1/products/manage/{}", product_id);
        let url = self.join(&path)?;
        let resp = self
            .http
            .put(url.clone())
            .headers(bearer_headers(bearer)?)
            .json(payload)
            .send()
            .await?;
        let status = resp.status().as_u16();
        if status >= 400 {
            let body = resp.text().await?;
            return Err(SimulatorError::Api {
                status,
                endpoint: url.to_string(),
                body,
            });
        }
        return Ok(status);
    }

    pub async fn receive_warehouse_stock(
        &self,
        staff_bearer: &str,
        payload: &StockReceiptPayload,
    ) -> SimResult<u16> {
        let url = self.join("/api/v1/warehouse/stock_receipts")?;
        let resp = self
            .http
            .post(url.clone())
            .headers(bearer_headers(staff_bearer)?)
            .json(payload)
            .send()
            .await?;
        let status = resp.status().as_u16();
        if status >= 400 {
            let body = resp.text().await?;
            return Err(SimulatorError::Api {
                status,
                endpoint: url.to_string(),
                body,
            });
        }
        return Ok(status);
    }

    pub async fn add_to_cart(&self, bearer: &str, sku: &str, quantity: u32) -> SimResult<u16> {
        let url = self.join("/api/v1/cart/items")?;
        let resp = self
            .http
            .post(url)
            .headers(bearer_headers(bearer)?)
            .json(&serde_json::json!({
                "sku": sku,
                "quantity": quantity
            }))
            .send()
            .await?;
        return Ok(resp.status().as_u16());
    }

    pub async fn checkout_order(
        &self,
        bearer: &str,
        idempotency_key: &str,
        shipping_address: &str,
    ) -> SimResult<u16> {
        let url = self.join("/api/v1/orders")?;
        let mut headers = bearer_headers(bearer)?;
        let idem_val = HeaderValue::from_str(idempotency_key).map_err(|err| {
            return SimulatorError::Config(format!("invalid idempotency header: {}", err));
        })?;
        headers.insert("Idempotency-Key", idem_val);
        let resp = self
            .http
            .post(url)
            .headers(headers)
            .json(&serde_json::json!({
                "shipping_address": shipping_address
            }))
            .send()
            .await?;
        return Ok(resp.status().as_u16());
    }

    pub async fn seller_bff_ping(&self, seller_host: &str) -> SimResult<u16> {
        let url = self.join("/bff/session")?;
        let mut headers = HeaderMap::new();
        let host_val = HeaderValue::from_str(seller_host).map_err(|err| {
            return SimulatorError::Config(format!("invalid seller host header: {}", err));
        })?;
        headers.insert("Host", host_val);
        let resp = self.http.get(url).headers(headers).send().await?;
        return Ok(resp.status().as_u16());
    }

    fn join(&self, path: &str) -> SimResult<Url> {
        return self.base_url.join(path).map_err(|err| {
            return SimulatorError::Config(format!("failed to construct URL '{}': {}", path, err));
        });
    }
}

fn bearer_headers(token: &str) -> SimResult<HeaderMap> {
    let mut headers = HeaderMap::new();
    let auth_val = HeaderValue::from_str(&format!("Bearer {}", token)).map_err(|err| {
        return SimulatorError::Config(format!("invalid bearer token: {}", err));
    })?;
    headers.insert(AUTHORIZATION, auth_val);
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    return Ok(headers);
}
