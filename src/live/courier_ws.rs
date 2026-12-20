use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

use crate::error::{SimResult, SimulatorError};
use crate::live::lab_guard::LabHostGuard;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeEventEnvelope<T: Serialize> {
    pub schema_version: u8,
    pub event: String,
    pub request_id: String,
    pub data: T,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourierDutyData {
    pub on_duty: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourierLocationPoint {
    pub latitude: f64,
    pub longitude: f64,
    pub heading_deg: f64,
    pub speed_kmh: f64,
    pub recorded_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourierLocationBatchData {
    pub points: Vec<CourierLocationPoint>,
}

pub fn build_duty_frame(on_duty: bool) -> SimResult<String> {
    let envelope = EdgeEventEnvelope {
        schema_version: 1,
        event: "courier.duty.set".to_string(),
        request_id: Uuid::new_v4().to_string(),
        data: CourierDutyData { on_duty },
    };
    return Ok(serde_json::to_string(&envelope)?);
}

pub fn build_location_ping_frame(point: CourierLocationPoint) -> SimResult<String> {
    let envelope = EdgeEventEnvelope {
        schema_version: 1,
        event: "courier.location.ping".to_string(),
        request_id: Uuid::new_v4().to_string(),
        data: point,
    };
    return Ok(serde_json::to_string(&envelope)?);
}

pub fn build_location_batch_frame(points: Vec<CourierLocationPoint>) -> SimResult<String> {
    let envelope = EdgeEventEnvelope {
        schema_version: 1,
        event: "courier.location.batch".to_string(),
        request_id: Uuid::new_v4().to_string(),
        data: CourierLocationBatchData { points },
    };
    return Ok(serde_json::to_string(&envelope)?);
}

pub async fn send_courier_telemetry_session(
    ws_url: &str,
    bearer_token: Option<&str>,
    frames: &[String],
) -> SimResult<usize> {
    let validated = LabHostGuard::validate_url(ws_url)?;
    let mut request = validated.as_str().into_client_request().map_err(|err| {
        return SimulatorError::WebSocket(format!("request build failed: {}", err));
    })?;

    if let Some(token) = bearer_token {
        let val = HeaderValue::from_str(&format!("Bearer {}", token)).map_err(|err| {
            return SimulatorError::WebSocket(format!("invalid bearer token: {}", err));
        })?;
        request.headers_mut().insert("Authorization", val);
    }

    let (mut ws_stream, _) = connect_async(request).await.map_err(|err| {
        return SimulatorError::WebSocket(format!("connect failed: {}", err));
    })?;

    let mut sent = 0_usize;
    for frame in frames {
        ws_stream
            .send(Message::Text(frame.clone()))
            .await
            .map_err(|err| {
                return SimulatorError::WebSocket(format!("send failed: {}", err));
            })?;
        sent += 1;
        if let Ok(Some(Ok(Message::Text(_)))) =
            tokio::time::timeout(std::time::Duration::from_millis(250), ws_stream.next()).await
        {
        }
    }

    let _ = ws_stream.close(None).await;
    return Ok(sent);
}
