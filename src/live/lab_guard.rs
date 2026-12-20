use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use url::Url;

use crate::error::{SimResult, SimulatorError};

pub struct LabHostGuard;

impl LabHostGuard {
    pub fn validate_url(raw_url: &str) -> SimResult<Url> {
        let parsed = Url::parse(raw_url).map_err(|err| {
            return SimulatorError::LabGuardRefused {
                url: raw_url.to_string(),
                reason: format!("invalid URL: {}", err),
            };
        })?;

        let scheme = parsed.scheme();
        if !matches!(scheme, "http" | "https" | "ws" | "wss") {
            return Err(SimulatorError::LabGuardRefused {
                url: raw_url.to_string(),
                reason: format!("unsupported scheme '{}'", scheme),
            });
        }

        let host = parsed.host_str().ok_or_else(|| {
            return SimulatorError::LabGuardRefused {
                url: raw_url.to_string(),
                reason: "URL is missing a host".to_string(),
            };
        })?;

        if !Self::is_allowed_lab_host(host) {
            return Err(SimulatorError::LabGuardRefused {
                url: raw_url.to_string(),
                reason: format!(
                    "host '{}' is not an allowed lab target (D5 prohibits production/public hosts)",
                    host
                ),
            });
        }

        return Ok(parsed);
    }

    pub fn is_allowed_lab_host(host: &str) -> bool {
        let trimmed = host.trim().trim_start_matches('[').trim_end_matches(']');
        let lower = trimmed.to_ascii_lowercase();
        if lower.is_empty() {
            return false;
        }
        if lower == "localhost"
            || lower.ends_with(".localhost")
            || lower.ends_with(".lab.local")
            || lower.ends_with(".internal")
            || lower.ends_with(".local")
        {
            return true;
        }

        if let Ok(ip) = lower.parse::<IpAddr>() {
            return match ip {
                IpAddr::V4(v4) => is_private_or_loopback_v4(v4),
                IpAddr::V6(v6) => is_private_or_loopback_v6(v6),
            };
        }

        if !lower.contains('.')
            && lower
                .chars()
                .all(|c| return c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return true;
        }

        return false;
    }
}

fn is_private_or_loopback_v4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    if ip.is_loopback() || ip.is_private() || ip.is_link_local() {
        return true;
    }
    return octets[0] == 100 && (64..=127).contains(&octets[1]);
}

fn is_private_or_loopback_v6(ip: Ipv6Addr) -> bool {
    if ip.is_loopback() {
        return true;
    }
    let first = ip.segments()[0];
    return (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80;
}
