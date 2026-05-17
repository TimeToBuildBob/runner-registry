//! Static descriptor for a known CLI agent runner.

use crate::capabilities::RunnerCapability;
use serde::Serialize;

/// Where a runner binary can be installed from / looked up in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallSource {
    /// Binary is available on the system `PATH`.
    Path,
    /// Installed via Homebrew (checked under `/opt/homebrew/bin` and `/usr/local/bin`).
    Homebrew,
    /// Installed as a global npm package.
    NpmGlobal,
    /// Installed via pipx.
    Pipx,
    /// Installed via `cargo install` into `~/.cargo/bin`.
    CargoBin,
    /// Bundled inside a macOS `.app` bundle.
    AppBundle,
    /// User-supplied explicit path in Engrave config.
    ManualPath,
}

/// Static metadata for a single known agent runner.
///
/// `RunnerDescriptor` is a compile-time constant: it captures everything Engrave
/// needs to _find_ and _understand_ a runner without actually running it yet.
/// The live probe result is stored in [`DetectedRunner`](crate::DetectedRunner).
///
/// Note: `Deserialize` is intentionally not derived. All descriptors are static
/// constants compiled into the binary; they are never read from external data.
#[derive(Debug, Clone, Serialize)]
pub struct RunnerDescriptor {
    /// Stable machine-readable identifier, e.g. `"claude"`, `"codex"`.
    pub id: &'static str,
    /// Human-readable name for display, e.g. `"Claude Code"`.
    pub display_name: &'static str,
    /// Possible binary names on disk, in order of preference.
    pub binary_names: &'static [&'static str],
    /// Where this runner is typically installed from.
    pub install_sources: &'static [InstallSource],
    /// Additional absolute paths to check beyond the standard search roots
    /// (e.g. app bundle helpers).
    pub extra_search_paths: &'static [&'static str],
    /// Flag that makes the runner print its version string to stdout/stderr.
    pub version_flag: &'static str,
    /// Flag that prints usage/help — used for capability parsing.
    pub help_flag: &'static str,
    /// Known provider env vars this runner reads for model API keys.
    pub api_key_envs: &'static [&'static str],
    /// Known base-URL env vars this runner uses to override the provider endpoint.
    pub provider_url_envs: &'static [&'static str],
    /// Credential file paths relative to `$HOME` for OAuth/session-token runners.
    ///
    /// When any of these paths exists under the user's home directory the runner
    /// is considered authenticated even if no API-key env var is set.
    pub credential_paths: &'static [&'static str],
    /// Capabilities this runner is statically known to support.
    pub capabilities: &'static [RunnerCapability],
    /// Whether the runner natively understands Engrave governance policy.
    pub governance_capable: bool,
    /// Whether the runner supports MCP server configuration.
    pub mcp_support: bool,
}

impl RunnerDescriptor {
    /// Returns `true` when the descriptor declares the given capability.
    pub fn has_capability(&self, cap: RunnerCapability) -> bool {
        self.capabilities.contains(&cap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::descriptors;

    #[test]
    fn all_descriptors_have_non_empty_id() {
        for d in descriptors::all() {
            assert!(!d.id.is_empty(), "descriptor id must be non-empty");
        }
    }

    #[test]
    fn all_descriptors_have_at_least_one_binary_name() {
        for d in descriptors::all() {
            assert!(
                !d.binary_names.is_empty(),
                "descriptor {} must have at least one binary name",
                d.id
            );
        }
    }

    #[test]
    fn has_capability_returns_true_for_declared_cap() {
        let claude = descriptors::claude();
        assert!(claude.has_capability(RunnerCapability::McpSupport));
        assert!(claude.has_capability(RunnerCapability::ModelFlag));
    }

    #[test]
    fn has_capability_returns_false_for_undeclared_cap() {
        // gptme does not claim MCP support
        let gptme = descriptors::gptme();
        assert!(!gptme.has_capability(RunnerCapability::McpSupport));
    }
}
