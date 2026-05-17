//! Static descriptor for Aider.

use crate::capabilities::RunnerCapability;
use crate::descriptor::{InstallSource, RunnerDescriptor};

pub static AIDER: RunnerDescriptor = RunnerDescriptor {
    id: "aider",
    display_name: "Aider",
    binary_names: &["aider"],
    install_sources: &[InstallSource::Pipx, InstallSource::Path],
    extra_search_paths: &[],
    version_flag: "--version",
    help_flag: "--help",
    // Aider uses OpenAI-compatible APIs; key env depends on selected backend.
    api_key_envs: &["OPENAI_API_KEY", "ANTHROPIC_API_KEY"],
    provider_url_envs: &["OPENAI_API_BASE"],
    credential_paths: &[],
    capabilities: &[
        RunnerCapability::ModelFlag,
        RunnerCapability::ProviderUrl,
        RunnerCapability::ApiKeyEnv,
        RunnerCapability::HeadlessMode,
    ],
    governance_capable: false,
    mcp_support: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aider_id_is_correct() {
        assert_eq!(AIDER.id, "aider");
        assert_eq!(AIDER.display_name, "Aider");
    }

    #[test]
    fn aider_install_source_includes_pipx() {
        assert!(AIDER.install_sources.contains(&InstallSource::Pipx));
    }

    #[test]
    fn aider_does_not_claim_mcp_or_sub_agent() {
        assert!(!AIDER.mcp_support);
        assert!(!AIDER.has_capability(RunnerCapability::McpSupport));
        assert!(!AIDER.has_capability(RunnerCapability::SubAgentSupport));
    }

    #[test]
    fn aider_provider_url_env_is_openai_api_base() {
        assert!(AIDER.provider_url_envs.contains(&"OPENAI_API_BASE"));
    }
}
