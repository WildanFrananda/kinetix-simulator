# CLAUDE.md — kinetix-simulator

This file holds design invariants for `kinetix-simulator` that the code enforces without inline comments.

## Three Modes, One Pure Domain Core

1. **Offline Generator (`generate`)**: Runs the deterministic Indonesian e-commerce simulation engine (`src/domain/`) and streams `kinetix-contracts`-aligned tables into Apache Parquet (`users`, `merchants`, `products`, `sessions`, `orders`, `order_items`, `payments`, `deliveries`, `reviews`, `fraud_labels`, `daily_sku_demand`) plus optional JSONL and a SHA-256 dataset manifest + Hugging Face Dataset Card (`CC BY 4.0`, Track C).
2. **Live Lab Driver (`live`)**: Spawns async virtual Buyers (JWT Bearer), Sellers (`/bff/` cookie sessions & catalog/pricing APIs), Couriers (Edge unified WebSocket `/ws/v1/events` `camelCase` JSON envelope per `EDGE-D5`), and Lab Admin bootstrap actors against `compose.lab.yaml`, with token-bucket rate-limit pacing and a live `ratatui` TUI dashboard (`--no-tui` for headless runs).
3. **Official Store Importer (`import-official-store`)**: Streams Amazon Berkeley Objects (`listings_*.json.gz`), maps `product_type` onto the canonical 12-class Kinetix taxonomy (matching `kinetix-insight-service/R/domain/kinetix_categories.R`), strips third-party/Amazon brand prefixes (`OS-D5`), resolves IDR prices and fallback weights strictly from a dated TOML table (`OS-D6`), derives idempotent SKUs `KXO-<item_id>`, creates or updates products through Catalog's real endpoints (`POST /api/v1/products/create`, `PUT /api/v1/products/manage/{id}`), and books stock through Warehouse (`POST /api/v1/warehouse/stock_receipts`).

## Lab-Only Guard (D5)

`LabHostGuard::validate_url` parses every configured base URL before any network socket opens. Only loopback (`localhost`, `127.0.0.1`, `::1`), RFC1918 private IPs, `*.lab.local`, `*.internal`, `*.localhost`, or single-label Docker Compose service hostnames (such as `kinetix-api-gateway`) are accepted. Public TLDs and production domains are unconditionally rejected.

## Stochastic Processes and Indonesian Calendar

- **Arrivals**: Non-homogeneous Poisson process (Lewis-Shedler thinning) combining WIB/WITA/WIT diurnal curves, weekly seasonality, Payday (`25th–1st`), Twin-Date & Harbolnas (`10.10`, `11.11`, `12.12`), and Ramadan/Lebaran multipliers.
- **Popularity & Personas**: Zipf item popularity, Latent Dirichlet buyer category affinities, Logit price elasticity, and Lognormal basket values.
- **Sessions & Flash Sales**: Discrete-time Markov session graph (`visit -> browse -> search -> view -> cart -> checkout -> paid | abandoned`) and self-exciting Hawkes flash-sale bursts.
- **Delivery & Reviews**: Indonesian city/province Haversine routes with regional weather/traffic multipliers, Gaussian courier GPS telemetry, and Ordinal Logit 1–5 star ratings sensitive to delivery delay and price value.
- **Ground-Truth Fraud Rings**: Five explicit attack patterns (`account_takeover`, `promo_voucher_abuse`, `fake_order_brushing`, `velocity_card_testing`, `merchant_buyer_courier_collusion`) emitted with exact `is_fraud`, `fraud_type`, `fraud_ring_id`, and `fraud_signal_reason` labels.
