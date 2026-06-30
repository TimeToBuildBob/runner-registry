//! Static descriptor for gptme.

use crate::capabilities::RunnerCapability;
use crate::descriptor::{InstallSource, RunnerDescriptor};

pub static GPTME: RunnerDescriptor = RunnerDescriptor {
    id: "gptme",
    display_name: "gptme",
    binary_names: &["gptme"],
    install_sources: &[InstallSource::Pipx, InstallSource::Path],
    extra_search_paths: &[],
    version_flag: "--version",
    help_flag: "--help",
    api_key_envs: &["OPENAI_API_KEY", "ANTHROPIC_API_KEY"],
    // gptme accepts OPENAI_API_BASE for OpenAI-compatible backends.
    provider_url_envs: &["OPENAI_API_BASE"],
    credential_paths: &[".config/gptme/config.toml"],
    capabilities: &[
        RunnerCapability::ModelFlag,
        RunnerCapability::ProviderUrl,
        RunnerCapability::ApiKeyEnv,
        RunnerCapability::McpSupport,
        RunnerCapability::ToolAllowDeny,
        RunnerCapability::ApprovalMode,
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
    fn gptme_id_is_correct() {
        assert_eq!(GPTME.id, "gptme");
        assert_eq!(GPTME.display_name, "gptme");
    }

    #[test]
    fn gptme_install_source_includes_pipx() {
        assert!(GPTME.install_sources.contains(&InstallSource::Pipx));
    }

    #[test]
    fn gptme_has_mcp_support() {
        assert!(GPTME.mcp_support);
        assert!(GPTME.has_capability(RunnerCapability::McpSupport));
    }

    #[test]
    fn gptme_has_tool_allow_deny_and_approval_mode() {
        assert!(GPTME.has_capability(RunnerCapability::ToolAllowDeny));
        assert!(GPTME.has_capability(RunnerCapability::ApprovalMode));
    }

    #[test]
    fn gptme_has_sub_agent_support() {
        assert!(GPTME.has_capability(RunnerCapability::SubAgentSupport));
    }

    #[test]
    fn gptme_has_model_flag_and_provider_url() {
        assert!(GPTME.has_capability(RunnerCapability::ModelFlag));
        assert!(GPTME.has_capability(RunnerCapability::ProviderUrl));
    }

    #[test]
    fn gptme_credential_path_includes_config_toml() {
        assert!(GPTME.credential_paths.contains(&".config/gptme/config.toml"));
    }
}
