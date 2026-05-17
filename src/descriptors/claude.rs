//! Static descriptor for Claude Code.

use crate::capabilities::RunnerCapability;
use crate::descriptor::{InstallSource, RunnerDescriptor};

pub static CLAUDE: RunnerDescriptor = RunnerDescriptor {
    id: "claude",
    display_name: "Claude Code",
    binary_names: &["claude"],
    install_sources: &[InstallSource::NpmGlobal, InstallSource::Path],
    // Claude Code ships via npm install -g @anthropic-ai/claude-code
    extra_search_paths: &[],
    version_flag: "--version",
    help_flag: "--help",
    api_key_envs: &["ANTHROPIC_API_KEY"],
    provider_url_envs: &["ANTHROPIC_BASE_URL"],
    // ~/.claude/settings.json is created on first OAuth login and serves as
    // the cheapest proxy for "user has authenticated at least once".
    credential_paths: &[".claude/settings.json"],
    capabilities: &[
        RunnerCapability::ModelFlag,
        RunnerCapability::ProviderUrl,
        RunnerCapability::ApiKeyEnv,
        RunnerCapability::McpSupport,
        RunnerCapability::ToolAllowDeny,
        RunnerCapability::ApprovalMode,
        RunnerCapability::WorktreeSupport,
        RunnerCapability::HeadlessMode,
        RunnerCapability::SubAgentSupport,
    ],
    governance_capable: false,
    mcp_support: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_id_is_correct() {
        assert_eq!(CLAUDE.id, "claude");
        assert_eq!(CLAUDE.display_name, "Claude Code");
    }

    #[test]
    fn claude_has_mcp_support() {
        assert!(CLAUDE.mcp_support);
        assert!(CLAUDE.has_capability(RunnerCapability::McpSupport));
    }

    #[test]
    fn claude_binary_name_is_claude() {
        assert!(CLAUDE.binary_names.contains(&"claude"));
    }

    #[test]
    fn claude_api_key_env_is_anthropic() {
        assert!(CLAUDE.api_key_envs.contains(&"ANTHROPIC_API_KEY"));
    }

    #[test]
    fn claude_provider_url_env_is_anthropic_base_url() {
        assert!(CLAUDE.provider_url_envs.contains(&"ANTHROPIC_BASE_URL"));
    }

    #[test]
    fn claude_has_oauth_credential_path() {
        assert!(CLAUDE.credential_paths.contains(&".claude/settings.json"));
    }
}
