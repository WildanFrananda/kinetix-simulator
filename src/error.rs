use thiserror::Error;

#[derive(Debug, Error)]
pub enum SimulatorError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("lab safety guard refused target URL '{url}': {reason}")]
    LabGuardRefused { url: String, reason: String },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml parse error: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("parquet error: {0}")]
    Parquet(#[from] parquet::errors::ParquetError),
    #[error("arrow error: {0}")]
    Arrow(#[from] arrow::error::ArrowError),
    #[error("http client error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("api error ({status}) at {endpoint}: {body}")]
    Api {
        status: u16,
        endpoint: String,
        body: String,
    },
    #[error("websocket error: {0}")]
    WebSocket(String),
    #[error("importer error: {0}")]
    Importer(String),
}

pub type SimResult<T> = Result<T, SimulatorError>;
