//! Live probe result for a single runner.

use crate::descriptor::RunnerDescriptor;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Whether the runner appears to be authenticated to its primary provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthStatus {
    /// At least one expected API-key env var is set.
    EnvPresent,
    /// A credentials file was found at a known path.
    FilePresent,
    /// Both env var and credentials file are absent.
    Absent,
    /// Status has not been checked yet.
    Unknown,
}

impl std::fmt::Display for AuthStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthStatus::EnvPresent => write!(f, "env key"),
            AuthStatus::FilePresent => write!(f, "session"),
            AuthStatus::Absent => write!(f, "not set"),
            AuthStatus::Unknown => write!(f, "unknown"),
        }
    }
}

/// Whether the runner has a local config file in a recognised location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigStatus {
    /// A config file was found at one of the runner's known config paths.
    Found,
    /// No config file was found at any known path.
    NotFound,
    /// Status has not been checked yet.
    Unknown,
}

/// The live result of probing a single runner on this machine.
///
/// A `DetectedRunner` is produced by [`RunnerProbe`](crate::RunnerProbe) and
/// carries everything discovered at runtime about a specific runner installation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedRunner {
    /// Stable id matching the originating [`RunnerDescriptor`].
    pub descriptor_id: &'static str,
    /// Whether the binary was found and is executable.
    pub installed: bool,
    /// Absolute path to the resolved binary, if found.
    pub resolved_path: Option<String>,
    /// Version string extracted from `--version` output, if available.
    pub version: Option<String>,
    /// Auth signal status for the runner's primary provider.
    pub auth_status: AuthStatus,
    /// Config file status.
    pub config_status: ConfigStatus,
    /// Any preflight warnings generated during detection.
    pub warnings: Vec<String>,
    /// When this detection result was collected.
    pub last_detected_at: DateTime<Utc>,
}

impl DetectedRunner {
    /// Construct a "not installed" sentinel for a descriptor.
    pub fn not_installed(descriptor: &RunnerDescriptor) -> Self {
        DetectedRunner {
            descriptor_id: descriptor.id,
            installed: false,
            resolved_path: None,
            version: None,
            auth_status: AuthStatus::Unknown,
            config_status: ConfigStatus::Unknown,
            warnings: Vec::new(),
            last_detected_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::descriptors;

    #[test]
    fn not_installed_sentinel_has_correct_id() {
        let desc = descriptors::claude();
        let dr = DetectedRunner::not_installed(desc);
        assert_eq!(dr.descriptor_id, "claude");
        assert!(!dr.installed);
        assert!(dr.resolved_path.is_none());
        assert!(dr.version.is_none());
    }

    #[test]
    fn detected_runner_serializes_to_json() {
        let desc = descriptors::codex();
        let dr = DetectedRunner::not_installed(desc);
        let json = serde_json::to_string(&dr).unwrap();
        assert!(json.contains("codex"));
    }
}
