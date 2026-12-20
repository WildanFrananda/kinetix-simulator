use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use flate2::write::GzEncoder;
use flate2::Compression;
use serde_json::{json, Value};
use tempfile::tempdir;
use tokio::net::TcpListener;

use kinetix_simulator::config::ScenarioConfig;
use kinetix_simulator::importer::official_store::{
    run_official_store_import, OfficialStoreImportOptions,
};
use kinetix_simulator::live::actors::{run_live_lab_driver, LiveRunOptions};
use kinetix_simulator::live::metrics::LiveMetrics;

#[derive(Default)]
struct TestLabState {
    next_product_id: i64,
    products_by_sku: HashMap<String, i64>,
    updated_ids: Vec<i64>,
    stock_receipts: Vec<String>,
    search_hits: usize,
    bff_hits: usize,
    ws_events: Vec<String>,
}

async fn handle_categories() -> Json<Value> {
    return Json(json!({
        "categories": [
            { "id": 1, "slug": "apparel", "name": "Apparel" },
            { "id": 2, "slug": "footwear", "name": "Footwear" },
            { "id": 3, "slug": "electronics", "name": "Electronics" },
            { "id": 4, "slug": "kitchen-dining", "name": "Kitchen & Dining" }
        ]
    }));
}

async fn handle_my_products(State(state): State<Arc<Mutex<TestLabState>>>) -> Json<Value> {
    let guard = state.lock().expect("lock state");
    let items: Vec<Value> = guard
        .products_by_sku
        .iter()
        .map(|(sku, id)| return json!({ "id": id, "sku": sku }))
        .collect();
    return Json(json!({ "products": items }));
}

async fn handle_create_product(
    State(state): State<Arc<Mutex<TestLabState>>>,
    Json(payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let mut guard = state.lock().expect("lock state");
    let sku = payload["sku"].as_str().unwrap_or_default().to_string();
    guard.next_product_id += 1;
    let id = guard.next_product_id;
    guard.products_by_sku.insert(sku.clone(), id);
    return (StatusCode::CREATED, Json(json!({ "id": id, "sku": sku })));
}

async fn handle_update_product(
    State(state): State<Arc<Mutex<TestLabState>>>,
    AxumPath(product_id): AxumPath<i64>,
    Json(_payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let mut guard = state.lock().expect("lock state");
    guard.updated_ids.push(product_id);
    return (StatusCode::OK, Json(json!({ "id": product_id })));
}

async fn handle_stock_receipt(
    State(state): State<Arc<Mutex<TestLabState>>>,
    Json(payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let mut guard = state.lock().expect("lock state");
    let key = payload["idempotency_key"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    guard.stock_receipts.push(key);
    return (StatusCode::CREATED, Json(json!({ "status": "ok" })));
}

async fn handle_search(State(state): State<Arc<Mutex<TestLabState>>>) -> Json<Value> {
    let mut guard = state.lock().expect("lock state");
    guard.search_hits += 1;
    return Json(json!({ "hits": [] }));
}

async fn handle_bff_session(State(state): State<Arc<Mutex<TestLabState>>>) -> Json<Value> {
    let mut guard = state.lock().expect("lock state");
    guard.bff_hits += 1;
    return Json(json!({ "authenticated": true }));
}

async fn handle_ws(
    ws: WebSocketUpgrade,
    State(state): State<Arc<Mutex<TestLabState>>>,
) -> impl IntoResponse {
    return ws.on_upgrade(move |socket| return handle_ws_socket(socket, state));
}

async fn handle_ws_socket(mut socket: WebSocket, state: Arc<Mutex<TestLabState>>) {
    while let Some(Ok(msg)) = socket.recv().await {
        if let Message::Text(text) = msg {
            if let Ok(val) = serde_json::from_str::<Value>(&text) {
                if let Some(event_name) = val.get("event").and_then(|v| return v.as_str()) {
                    let mut guard = state.lock().expect("lock state");
                    guard.ws_events.push(event_name.to_string());
                }
            }
            let _ = socket
                .send(Message::Text(
                    json!({ "event": "ack", "schemaVersion": 1 }).to_string(),
                ))
                .await;
        }
    }
}

async fn spawn_test_lab_server() -> (String, String, Arc<Mutex<TestLabState>>) {
    let state = Arc::new(Mutex::new(TestLabState::default()));
    let app = Router::new()
        .route("/api/v1/categories", get(handle_categories))
        .route("/api/v1/products/mine", get(handle_my_products))
        .route("/api/v1/products/create", post(handle_create_product))
        .route("/api/v1/products/manage/:id", put(handle_update_product))
        .route(
            "/api/v1/warehouse/stock_receipts",
            post(handle_stock_receipt),
        )
        .route("/api/v1/products/search", get(handle_search))
        .route("/bff/session", get(handle_bff_session))
        .route("/ws/v1/events", get(handle_ws))
        .with_state(Arc::clone(&state));

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind local port");
    let addr = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let base_http = format!("http://{}", addr);
    let ws_url = format!("ws://{}/ws/v1/events", addr);
    return (base_http, ws_url, state);
}

#[tokio::test]
async fn official_store_importer_creates_then_updates_idempotently() {
    let (base_http, _, state) = spawn_test_lab_server().await;
    let dir = tempdir().expect("create tempdir");
    let gz_path = dir.path().join("listings_0.json.gz");

    let file = File::create(&gz_path).expect("create gz");
    let mut encoder = GzEncoder::new(file, Compression::default());
    let sample_lines = [
        json!({
            "item_id": "B001SAMPLE",
            "item_name": [{ "language_tag": "en_US", "value": "Amazon Basics USB-C Fast Charging Cable" }],
            "brand": [{ "language_tag": "en_US", "value": "Amazon Basics" }],
            "product_type": [{ "value": "ELECTRONIC_CABLE" }],
            "item_weight": [{ "normalized_value": { "value": 0.25, "unit": "pounds" } }],
            "main_image_id": "img001"
        })
        .to_string(),
        json!({
            "item_id": "B002SAMPLE",
            "item_name": [{ "language_tag": "en_US", "value": "Stone & Beam Stainless Saute Fry Pan" }],
            "brand": [{ "language_tag": "en_US", "value": "Stone & Beam" }],
            "product_type": [{ "value": "SAUTE_FRY_PAN" }],
            "main_image_id": "img002"
        })
        .to_string(),
    ];
    for line in sample_lines {
        writeln!(encoder, "{}", line).expect("write line");
    }
    encoder.finish().expect("finish gzip");

    let opts = OfficialStoreImportOptions {
        abo_path: dir.path().to_path_buf(),
        gateway_url: base_http,
        accept_self_signed_lab_tls: false,
        seller_bearer: "test-seller-jwt".to_string(),
        staff_bearer: Some("test-staff-jwt".to_string()),
        merchant_principal_id: Some("merchant-official-001".to_string()),
        warehouse_bin_code: Some("A-01-01".to_string()),
        image_base_url: Some("https://storage.lab.local/official".to_string()),
        max_items: 100,
        requests_per_second: 100.0,
        dry_run: false,
    };

    let first_run =
        run_official_store_import(Path::new("config/abo_pricing_2026_12.toml"), opts.clone())
            .await
            .expect("first import succeeds");
    assert_eq!(first_run.total_prepared, 2);
    assert_eq!(first_run.created, 2);
    assert_eq!(first_run.updated, 0);
    assert_eq!(first_run.stock_receipts_booked, 2);

    let second_run = run_official_store_import(Path::new("config/abo_pricing_2026_12.toml"), opts)
        .await
        .expect("second import updates idempotently");
    assert_eq!(second_run.created, 0);
    assert_eq!(second_run.updated, 2);

    let guard = state.lock().expect("lock state");
    assert_eq!(guard.products_by_sku.len(), 2);
    assert!(guard.products_by_sku.contains_key("KXO-B001SAMPLE"));
    assert!(guard.products_by_sku.contains_key("KXO-B002SAMPLE"));
    assert_eq!(guard.updated_ids.len(), 2);
    assert_eq!(guard.stock_receipts.len(), 4);
}

#[tokio::test]
async fn live_lab_driver_exercises_buyers_sellers_and_courier_edge_ws() {
    let (base_http, ws_url, state) = spawn_test_lab_server().await;
    let mut cfg = ScenarioConfig::from_path(Path::new("config/default_indonesia.toml"))
        .expect("default config must load");
    cfg.live.buyer_workers = 2;
    cfg.live.seller_workers = 1;
    cfg.live.courier_workers = 1;
    cfg.live.max_requests_per_second = 40.0;
    cfg.live.tick_interval_ms = 50;
    cfg.live.duration_seconds = 1;

    let metrics = LiveMetrics::new(2, 1, 1, "normal".to_string());
    run_live_lab_driver(
        &cfg,
        LiveRunOptions {
            gateway_url: base_http,
            ws_events_url: ws_url,
            seller_host: "seller.lab.local".to_string(),
            buyer_bearer: None,
            courier_bearer: Some("test-courier-jwt".to_string()),
            accept_self_signed_lab_tls: false,
            duration_seconds: 1,
        },
        metrics.clone(),
    )
    .await
    .expect("live driver succeeds");

    let snap = metrics.snapshot();
    assert!(snap.total_requests > 0);
    assert!(snap.total_ws_frames > 0);
    assert_eq!(snap.total_errors, 0);

    let guard = state.lock().expect("lock state");
    assert!(guard.search_hits > 0);
    assert!(guard.bff_hits > 0);
    assert!(guard.ws_events.contains(&"courier.duty.set".to_string()));
    assert!(guard
        .ws_events
        .contains(&"courier.location.batch".to_string()));
}
