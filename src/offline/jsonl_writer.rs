use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Serialize;

use crate::domain::entities::SimulationDataset;
use crate::error::SimResult;

#[derive(Serialize)]
struct EventEnvelope<'a, T: Serialize> {
    schema_version: u8,
    event_type: &'a str,
    payload: &'a T,
}

pub fn write_events_jsonl(dataset: &SimulationDataset, output_path: &Path) -> SimResult<usize> {
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);
    let mut count = 0_usize;

    for session in &dataset.sessions {
        let line = serde_json::to_string(&EventEnvelope {
            schema_version: 1,
            event_type: "session.recorded",
            payload: session,
        })?;
        writeln!(writer, "{}", line)?;
        count += 1;
    }

    for order in &dataset.orders {
        let line = serde_json::to_string(&EventEnvelope {
            schema_version: 1,
            event_type: "order.created",
            payload: order,
        })?;
        writeln!(writer, "{}", line)?;
        count += 1;
    }

    for payment in &dataset.payments {
        let line = serde_json::to_string(&EventEnvelope {
            schema_version: 1,
            event_type: "payment.recorded",
            payload: payment,
        })?;
        writeln!(writer, "{}", line)?;
        count += 1;
    }

    for delivery in &dataset.deliveries {
        let line = serde_json::to_string(&EventEnvelope {
            schema_version: 1,
            event_type: "delivery.completed",
            payload: delivery,
        })?;
        writeln!(writer, "{}", line)?;
        count += 1;
    }

    for review in &dataset.reviews {
        let line = serde_json::to_string(&EventEnvelope {
            schema_version: 1,
            event_type: "review.submitted",
            payload: review,
        })?;
        writeln!(writer, "{}", line)?;
        count += 1;
    }

    writer.flush()?;
    return Ok(count);
}
