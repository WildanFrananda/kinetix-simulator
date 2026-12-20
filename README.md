# kinetix-simulator

Public deterministic Rust e-commerce traffic simulator, synthetic dataset generator (Track C), and Official Store Amazon Berkeley Objects (ABO) importer for the Kinetix ecosystem.

> **Lab and offline only (`INSIGHT-SERVICE.md` D5):** `kinetix-simulator` enforces a hard host guard that refuses non-lab/public URLs.

## Modes

- `kinetix-simulator generate --config config/default_indonesia.toml --output output/track_c` — deterministic Parquet/JSONL synthetic Indonesian e-commerce event generator with ground-truth fraud labels and Hugging Face Dataset Card staging.
- `kinetix-simulator live --config config/default_indonesia.toml --gateway-url https://localhost:8443` — live virtual buyers, sellers, and couriers against the Kinetix lab stack with a live `ratatui` TUI monitor (`--no-tui` for headless JSON logs).
- `kinetix-simulator import-official-store --abo-path ./abo --pricing-config config/abo_pricing_2026_12.toml --gateway-url https://localhost:8443` — idempotent Official Store importer (`KXO-<item_id>` SKU, canonical 12-class taxonomy, brand stripping, dated IDR pricing/weight table, Warehouse stock intake).
- `kinetix-simulator validate-config --config config/default_indonesia.toml` — strict fail-fast scenario config validation.

## Verification

```sh
./bin/ci
```

## Licence

- Source code: **Apache-2.0** ([LICENSE](LICENSE))
- Generated Track C synthetic dataset: **CC BY 4.0** (explicitly labelled synthetic)
