//! Static descriptor for Codex CLI (OpenAI).

use crate::capabilities::RunnerCapability;
use crate::descriptor::{InstallSource, RunnerDescriptor};

pub static CODEX: RunnerDescriptor = RunnerDescriptor {
    id: "codex",
    display_name: "Codex CLI",
    binary_names: &["codex"],
    install_sources: &[InstallSource::NpmGlobal, InstallSource::Path],
    extra_search_paths: &[],
    version_flag: "--version",
    help_flag: "--help",
    api_key_envs: &["OPENAI_API_KEY"],
    provider_url_envs: &["OPENAI_BASE_URL"],
    // ~/.codex/auth.json is written by `codex auth login`.
    credential_paths: &[".codex/auth.json"],
    capabilities: &[
        RunnerCapability::ModelFlag,
        RunnerCapability::ProviderUrl,
        RunnerCapability::ApiKeyEnv,
        RunnerCapability::ApprovalMode,
        RunnerCapability::SandboxMode,
        RunnerCapability::HeadlessMode,
        RunnerCapability::SubAgentSupport,
    ],
    governance_capable: false,
    mcp_support: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_id_is_correct() {
        assert_eq!(CODEX.id, "codex");
        assert_eq!(CODEX.display_name, "Codex CLI");
    }

    #[test]
    fn codex_has_sandbox_mode() {
        assert!(CODEX.has_capability(RunnerCapability::SandboxMode));
    }

    #[test]
    fn codex_does_not_have_mcp_support() {
        assert!(!CODEX.mcp_support);
        assert!(!CODEX.has_capability(RunnerCapability::McpSupport));
    }

    #[test]
    fn codex_api_key_env_is_openai() {
        assert!(CODEX.api_key_envs.contains(&"OPENAI_API_KEY"));
    }

    #[test]
    fn codex_has_oauth_credential_path() {
        assert!(CODEX.credential_paths.contains(&".codex/auth.json"));
    }
}
