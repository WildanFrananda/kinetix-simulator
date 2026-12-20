# AGENTS.md — kinetix-simulator

`kinetix-simulator` is Kinetix's public Rust traffic simulator, offline synthetic e-commerce dataset generator (Track C), and Official Store ABO importer (`OFFICIAL-STORE.md` OS-D8). It is a client and tool, not a microservice (`INSIGHT-SERVICE.md` D4, D5, D18, D19).

## Mandatory Rules

1. **Lab and Offline Only (D5):** Never weaken or bypass `src/live/lab_guard.rs`. Live driver and importer targets MUST be strictly local/lab hosts (`localhost`, `127.0.0.1`, `::1`, RFC1918 private IPs, `*.lab.local`, `*.internal`, `*.localhost`, or single-label Docker service hostnames). Public or production domains are refused at startup.
2. **100% English & Zero Comments in Rust Source:** All files in `src/` and `tests/` MUST contain zero comments (`//`, `/*`), be strictly English, and use explicit `return` statements (`[lints.clippy] needless_return = "allow"`).
3. **Deterministic Simulation:** Every stochastic draw in `src/domain/` MUST consume an explicit seeded `ChaCha8Rng` passed from configuration — never `thread_rng()` or wall-clock entropy.
4. **Zero Hardcoded Fallbacks:** All lab credentials, endpoints, pricing tables, and scenario parameters come from TOML config files or environment variables.
5. **Verification Gate:** Run `./bin/ci` (or `bin/dev ./bin/ci`) and confirm `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `./scripts/check_house_style.sh` pass 100% before committing.
