//! Static descriptor for Gemini CLI (Google).

use crate::capabilities::RunnerCapability;
use crate::descriptor::{InstallSource, RunnerDescriptor};

pub static GEMINI: RunnerDescriptor = RunnerDescriptor {
    id: "gemini",
    display_name: "Gemini CLI",
    binary_names: &["gemini"],
    install_sources: &[InstallSource::NpmGlobal, InstallSource::Path],
    extra_search_paths: &[],
    version_flag: "--version",
    help_flag: "--help",
    api_key_envs: &["GEMINI_API_KEY", "GOOGLE_API_KEY"],
    // gemini-cli reads either GEMINI_BASE_URL (newer builds) or
    // GOOGLE_GEMINI_BASE_URL (older); pin both so neither version can bypass
    // the Engrave proxy. launch.rs::build_launch_command iterates this slice
    // and emits one (k, proxy_url) env entry per name.
    provider_url_envs: &["GEMINI_BASE_URL", "GOOGLE_GEMINI_BASE_URL"],
    // ~/.gemini/oauth_creds.json is written by `gemini auth login`.
    credential_paths: &[".gemini/oauth_creds.json"],
    capabilities: &[
        RunnerCapability::ModelFlag,
        RunnerCapability::ProviderUrl,
        RunnerCapability::ApiKeyEnv,
        RunnerCapability::PolicyFile,
        RunnerCapability::ApprovalMode,
        RunnerCapability::SandboxMode,
        RunnerCapability::HeadlessMode,
    ],
    governance_capable: false,
    mcp_support: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_id_is_correct() {
        assert_eq!(GEMINI.id, "gemini");
        assert_eq!(GEMINI.display_name, "Gemini CLI");
    }

    #[test]
    fn gemini_has_policy_file_support() {
        assert!(GEMINI.has_capability(RunnerCapability::PolicyFile));
    }

    #[test]
    fn gemini_accepts_two_api_key_envs() {
        assert!(GEMINI.api_key_envs.contains(&"GEMINI_API_KEY"));
        assert!(GEMINI.api_key_envs.contains(&"GOOGLE_API_KEY"));
    }

    #[test]
    fn gemini_provider_url_env_is_google_gemini() {
        assert!(GEMINI.provider_url_envs.contains(&"GOOGLE_GEMINI_BASE_URL"));
    }

    #[test]
    fn gemini_provider_url_envs_cover_both_aliases() {
        // gemini-cli reads either name across versions; both must be set so
        // neither version can bypass the proxy.
        assert!(GEMINI.provider_url_envs.contains(&"GEMINI_BASE_URL"));
        assert!(GEMINI.provider_url_envs.contains(&"GOOGLE_GEMINI_BASE_URL"));
    }

    #[test]
    fn gemini_has_oauth_credential_path() {
        assert!(GEMINI
            .credential_paths
            .contains(&".gemini/oauth_creds.json"));
    }
}
