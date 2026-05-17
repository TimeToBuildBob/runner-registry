//! Normalised capability flags for runner descriptors and detected runners.

use serde::{Deserialize, Serialize};

/// A single capability that a runner may or may not support.
///
/// Every capability maps to a concrete control surface that Engrave exposes when
/// building governed launch commands or rendering runner cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerCapability {
    /// Runner accepts a `--model` flag or equivalent to select the model.
    ModelFlag,
    /// Runner accepts a base URL env var or flag to override the provider endpoint.
    ProviderUrl,
    /// Runner reads an API key from an environment variable.
    ApiKeyEnv,
    /// Runner accepts a policy or rules file path.
    PolicyFile,
    /// Runner supports MCP (Model Context Protocol) server configuration.
    McpSupport,
    /// Runner accepts tool allow/deny lists.
    ToolAllowDeny,
    /// Runner supports an approval-mode flag (e.g. `--permission-mode`).
    ApprovalMode,
    /// Runner supports a sandbox / restricted execution mode.
    SandboxMode,
    /// Runner has native git worktree awareness.
    WorktreeSupport,
    /// Runner can operate in a non-interactive / headless mode.
    HeadlessMode,
    /// Runner can spawn or delegate to sub-agents.
    SubAgentSupport,
}

impl RunnerCapability {
    /// Human-readable label for display in control surfaces.
    pub fn label(&self) -> &'static str {
        match self {
            RunnerCapability::ModelFlag => "Model Selection",
            RunnerCapability::ProviderUrl => "Provider Base URL",
            RunnerCapability::ApiKeyEnv => "API Key Env",
            RunnerCapability::PolicyFile => "Policy File",
            RunnerCapability::McpSupport => "MCP Support",
            RunnerCapability::ToolAllowDeny => "Tool Allow/Deny",
            RunnerCapability::ApprovalMode => "Approval Mode",
            RunnerCapability::SandboxMode => "Sandbox Mode",
            RunnerCapability::WorktreeSupport => "Worktree Support",
            RunnerCapability::HeadlessMode => "Headless Mode",
            RunnerCapability::SubAgentSupport => "Sub-Agent Support",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_is_non_empty_for_all_variants() {
        let variants = [
            RunnerCapability::ModelFlag,
            RunnerCapability::ProviderUrl,
            RunnerCapability::ApiKeyEnv,
            RunnerCapability::PolicyFile,
            RunnerCapability::McpSupport,
            RunnerCapability::ToolAllowDeny,
            RunnerCapability::ApprovalMode,
            RunnerCapability::SandboxMode,
            RunnerCapability::WorktreeSupport,
            RunnerCapability::HeadlessMode,
            RunnerCapability::SubAgentSupport,
        ];
        for v in &variants {
            assert!(!v.label().is_empty(), "label must be non-empty for {:?}", v);
        }
    }

    #[test]
    fn capability_round_trips_through_json() {
        let cap = RunnerCapability::McpSupport;
        let json = serde_json::to_string(&cap).unwrap();
        let back: RunnerCapability = serde_json::from_str(&json).unwrap();
        assert_eq!(cap, back);
    }
}
