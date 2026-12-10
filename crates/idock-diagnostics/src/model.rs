use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
    Skipped,
}

impl fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckStatus::Pass => write!(f, "PASS"),
            CheckStatus::Warn => write!(f, "WARN"),
            CheckStatus::Fail => write!(f, "FAIL"),
            CheckStatus::Skipped => write!(f, "SKIP"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckLayer {
    L1UsbAndAppleServices,
    L2DiscoveryAndPairing,
    L3DeveloperMode,
    L4CoreDeviceTunnel,
    L5WdaRunner,
    L6FirewallAndMdns,
    L7WifiAndNetwork,
    L8GpuAndMediaDecoder,
}

impl CheckLayer {
    pub fn label(&self) -> &'static str {
        match self {
            CheckLayer::L1UsbAndAppleServices => "L1: USB & Apple Services",
            CheckLayer::L2DiscoveryAndPairing => "L2: Device Discovery & Pairing",
            CheckLayer::L3DeveloperMode => "L3: Developer Mode & Trust",
            CheckLayer::L4CoreDeviceTunnel => "L4: iOS 17+ CoreDevice / DDI",
            CheckLayer::L5WdaRunner => "L5: WebDriverAgent (WDA)",
            CheckLayer::L6FirewallAndMdns => "L6: Windows Firewall & mDNS",
            CheckLayer::L7WifiAndNetwork => "L7: Local Wi-Fi & Network",
            CheckLayer::L8GpuAndMediaDecoder => "L8: GPU & Media Foundation",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixAction {
    pub id: String,
    pub description: String,
    pub requires_admin: bool,
    pub command_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticCheck {
    pub code: String,
    pub layer: CheckLayer,
    pub title: String,
    pub status: CheckStatus,
    pub summary: String,
    pub details: Option<String>,
    pub remediation: Option<String>,
    pub fix_action: Option<FixAction>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub generated_at: DateTime<Utc>,
    pub os: String,
    pub arch: String,
    pub checks: Vec<DiagnosticCheck>,
    pub redacted: bool,
}

impl DiagnosticReport {
    pub fn count_by_status(&self, status: CheckStatus) -> usize {
        self.checks.iter().filter(|c| c.status == status).count()
    }

    pub fn has_failures(&self) -> bool {
        self.count_by_status(CheckStatus::Fail) > 0
    }

    pub fn fixable_actions(&self) -> Vec<&FixAction> {
        self.checks
            .iter()
            .filter_map(|c| c.fix_action.as_ref())
            .collect()
    }

    /// Returns a privacy-safe copy with UDIDs and private IPv4 addresses masked for bug reports.
    pub fn redacted(&self) -> Self {
        let mut clone = self.clone();
        clone.redacted = true;
        for check in &mut clone.checks {
            check.summary = redact_sensitive(&check.summary);
            if let Some(d) = &check.details {
                check.details = Some(redact_sensitive(d));
            }
        }
        clone
    }
}

pub fn redact_sensitive(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for token in input.split_inclusive(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        let trimmed = token.trim_end_matches(|c: char| c.is_whitespace() || c == ',' || c == ';');
        let suffix = &token[trimmed.len()..];

        if is_private_ipv4(trimmed) {
            out.push_str("<LAN-IP>");
            out.push_str(suffix);
        } else if looks_like_udid(trimmed) {
            let tail = &trimmed[trimmed.len().saturating_sub(4)..];
            out.push_str(&format!("<UDID-****{tail}>"));
            out.push_str(suffix);
        } else {
            out.push_str(token);
        }
    }
    out
}

fn is_private_ipv4(s: &str) -> bool {
    let clean = s.split(':').next().unwrap_or(s);
    if let Ok(ip) = clean.parse::<std::net::Ipv4Addr>() {
        ip.is_private()
    } else {
        false
    }
}

fn looks_like_udid(s: &str) -> bool {
    let clean = s.trim_matches(|c| c == '(' || c == ')' || c == '\'' || c == '"');
    // Classic 40-hex UDID or modern 00008110-001A2B3C4D5E6F7A (25 chars with hyphen)
    let is_legacy = clean.len() == 40 && clean.chars().all(|c| c.is_ascii_hexdigit());
    let is_modern = clean.len() == 25
        && clean.as_bytes()[8] == b'-'
        && clean
            .chars()
            .enumerate()
            .all(|(i, c)| i == 8 || c.is_ascii_hexdigit());
    is_legacy || is_modern
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_udid_and_private_ip_only() {
        let raw = "Connected device 00008110-001A2B3C4D5E6F7A at 192.168.1.42 via 127.0.0.1:27015";
        let masked = redact_sensitive(raw);
        assert!(masked.contains("<UDID-****6F7A>"));
        assert!(masked.contains("<LAN-IP>"));
        assert!(masked.contains("127.0.0.1:27015"));
    }
}
