//! Launch command generation for governed agent runners.
//!
//! Phase B of the runner-registry plan: given a [`DetectedRunner`] and a
//! [`LaunchConfig`], produce the exact [`LaunchCommand`] (program, args, env,
//! working directory) that Engrave should execute.

use std::path::PathBuf;

use crate::descriptors;
use crate::detected::DetectedRunner;

/// Configuration supplied by the caller to customise the launch command.
#[derive(Debug, Clone)]
pub struct LaunchConfig {
    /// The prompt text to send to the runner.
    pub prompt: String,
    /// Model override, e.g. `"claude-sonnet-4-20250514"`.
    pub model: Option<String>,
    /// Engrave proxy base URL to inject via provider env vars.
    pub proxy_base_url: Option<String>,
    /// Whether to enable fully-autonomous / no-approval mode.
    pub full_auto: bool,
    /// Path to a context file (CLAUDE.md, AGENTS.md, etc.).
    pub context_file: Option<String>,
    /// Additional CLI arguments appended after the generated ones.
    pub extra_args: Vec<String>,
    /// Additional environment variables merged into the launch env.
    pub extra_env: Vec<(String, String)>,
    /// Working directory for the spawned process.
    pub working_dir: Option<PathBuf>,
}

/// The fully-resolved command ready for process spawning.
#[derive(Debug, Clone)]
pub struct LaunchCommand {
    /// Absolute path to the runner binary.
    pub program: PathBuf,
    /// CLI arguments (does not include the program itself).
    pub args: Vec<String>,
    /// Environment variables to set for the child process.
    pub env: Vec<(String, String)>,
    /// Working directory, if specified.
    pub working_dir: Option<PathBuf>,
}

/// Errors that can occur while building a launch command.
#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("runner '{0}' is not installed or has no resolved path")]
    NotInstalled(String),
    #[error("unknown runner descriptor id: '{0}'")]
    UnknownRunner(String),
}

/// Build a launch command for the given detected runner and config.
///
/// Dispatches to the appropriate per-runner builder based on
/// `detected.descriptor_id`.
pub fn build_launch_command(
    detected: &DetectedRunner,
    config: &LaunchConfig,
) -> Result<LaunchCommand, LaunchError> {
    if !detected.installed {
        return Err(LaunchError::NotInstalled(
            detected.descriptor_id.to_string(),
        ));
    }

    let program = PathBuf::from(
        detected
            .resolved_path
            .as_deref()
            .ok_or_else(|| LaunchError::NotInstalled(detected.descriptor_id.to_string()))?,
    );

    match detected.descriptor_id {
        "claude" => build_claude(program, config),
        "codex" => build_codex(program, config),
        "gemini" => build_gemini(program, config),
        "aider" => build_aider(program, config),
        "gptme" => build_gptme(program, config),
        other => Err(LaunchError::UnknownRunner(other.to_string())),
    }
}

// ---------------------------------------------------------------------------
// Per-runner builders
// ---------------------------------------------------------------------------

fn build_claude(program: PathBuf, config: &LaunchConfig) -> Result<LaunchCommand, LaunchError> {
    let descriptor = descriptors::claude();
    let mut args = vec![
        "--print".to_string(),
        "--output-format".to_string(),
        "stream-json".to_string(),
    ];

    if config.full_auto {
        args.push("--permission-mode".to_string());
        args.push("auto".to_string());
    }

    if let Some(ref model) = config.model {
        args.push("--model".to_string());
        args.push(model.clone());
    }

    // Prompt is passed via -p flag
    args.push("-p".to_string());
    args.push(config.prompt.clone());

    args.extend(config.extra_args.iter().cloned());

    let mut env = config.extra_env.clone();
    if let Some(ref url) = config.proxy_base_url {
        for env_name in descriptor.provider_url_envs {
            env.push((env_name.to_string(), url.clone()));
        }
    }

    Ok(LaunchCommand {
        program,
        args,
        env,
        working_dir: config.working_dir.clone(),
    })
}

fn build_codex(program: PathBuf, config: &LaunchConfig) -> Result<LaunchCommand, LaunchError> {
    let descriptor = descriptors::codex();
    let mut args = vec!["exec".to_string()];

    if config.full_auto {
        args.push("--full-auto".to_string());
    }

    if let Some(ref model) = config.model {
        args.push("--model".to_string());
        args.push(model.clone());
    }

    // Prompt is the trailing positional argument
    args.push(config.prompt.clone());

    args.extend(config.extra_args.iter().cloned());

    let mut env = config.extra_env.clone();
    if let Some(ref url) = config.proxy_base_url {
        for env_name in descriptor.provider_url_envs {
            env.push((env_name.to_string(), url.clone()));
        }
    }

    Ok(LaunchCommand {
        program,
        args,
        env,
        working_dir: config.working_dir.clone(),
    })
}

fn build_gemini(program: PathBuf, config: &LaunchConfig) -> Result<LaunchCommand, LaunchError> {
    let descriptor = descriptors::gemini();
    let mut args = Vec::new();

    if config.full_auto {
        args.push("--yolo".to_string());
    }

    if let Some(ref model) = config.model {
        args.push("--model".to_string());
        args.push(model.clone());
    }

    // Prompt via -p flag
    args.push("-p".to_string());
    args.push(config.prompt.clone());

    args.extend(config.extra_args.iter().cloned());

    let mut env = config.extra_env.clone();
    if let Some(ref url) = config.proxy_base_url {
        for env_name in descriptor.provider_url_envs {
            env.push((env_name.to_string(), url.clone()));
        }
    }

    Ok(LaunchCommand {
        program,
        args,
        env,
        working_dir: config.working_dir.clone(),
    })
}

fn build_aider(program: PathBuf, config: &LaunchConfig) -> Result<LaunchCommand, LaunchError> {
    let descriptor = descriptors::aider();
    let mut args = vec!["--yes-always".to_string(), "--no-auto-commits".to_string()];

    if let Some(ref model) = config.model {
        args.push("--model".to_string());
        args.push(model.clone());
    }

    // Prompt via --message flag
    args.push("--message".to_string());
    args.push(config.prompt.clone());

    args.extend(config.extra_args.iter().cloned());

    let mut env = config.extra_env.clone();
    if let Some(ref url) = config.proxy_base_url {
        for env_name in descriptor.provider_url_envs {
            env.push((env_name.to_string(), url.clone()));
        }
    }

    Ok(LaunchCommand {
        program,
        args,
        env,
        working_dir: config.working_dir.clone(),
    })
}

fn build_gptme(program: PathBuf, config: &LaunchConfig) -> Result<LaunchCommand, LaunchError> {
    let descriptor = descriptors::gptme();
    let mut args = vec!["--non-interactive".to_string()];

    if let Some(ref model) = config.model {
        args.push("--model".to_string());
        args.push(model.clone());
    }

    // Prompt is the trailing positional argument
    args.push(config.prompt.clone());

    args.extend(config.extra_args.iter().cloned());

    let mut env = config.extra_env.clone();
    if let Some(ref url) = config.proxy_base_url {
        for env_name in descriptor.provider_url_envs {
            env.push((env_name.to_string(), url.clone()));
        }
    }

    Ok(LaunchCommand {
        program,
        args,
        env,
        working_dir: config.working_dir.clone(),
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detected::{AuthStatus, ConfigStatus};
    use chrono::Utc;

    /// Helper to create a mock detected runner for testing.
    fn mock_detected(id: &'static str, path: &str) -> DetectedRunner {
        DetectedRunner {
            descriptor_id: id,
            installed: true,
            resolved_path: Some(path.to_string()),
            version: Some("1.0.0".to_string()),
            auth_status: AuthStatus::EnvPresent,
            config_status: ConfigStatus::Found,
            warnings: Vec::new(),
            last_detected_at: Utc::now(),
        }
    }

    fn base_config(prompt: &str) -> LaunchConfig {
        LaunchConfig {
            prompt: prompt.to_string(),
            model: None,
            proxy_base_url: None,
            full_auto: false,
            context_file: None,
            extra_args: Vec::new(),
            extra_env: Vec::new(),
            working_dir: None,
        }
    }

    // -- Claude --

    #[test]
    fn claude_base_command() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let config = base_config("hello");
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert_eq!(cmd.program, PathBuf::from("/usr/bin/claude"));
        assert!(cmd.args.contains(&"--print".to_string()));
        assert!(cmd.args.contains(&"stream-json".to_string()));
        assert!(cmd.args.contains(&"hello".to_string()));
    }

    #[test]
    fn claude_full_auto_adds_permission_mode() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let mut config = base_config("task");
        config.full_auto = true;
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert!(cmd.args.contains(&"--permission-mode".to_string()));
        assert!(cmd.args.contains(&"auto".to_string()));
    }

    #[test]
    fn claude_model_flag() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let mut config = base_config("task");
        config.model = Some("claude-sonnet-4-20250514".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let model_idx = cmd.args.iter().position(|a| a == "--model").unwrap();
        assert_eq!(cmd.args[model_idx + 1], "claude-sonnet-4-20250514");
    }

    #[test]
    fn claude_proxy_url_sets_env() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let mut config = base_config("task");
        config.proxy_base_url = Some("http://127.0.0.1:4554".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let env_entry = cmd
            .env
            .iter()
            .find(|(k, _)| k == "ANTHROPIC_BASE_URL")
            .unwrap();
        assert_eq!(env_entry.1, "http://127.0.0.1:4554");
    }

    // -- Codex --

    #[test]
    fn codex_base_command() {
        let detected = mock_detected("codex", "/usr/bin/codex");
        let config = base_config("fix bug");
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert_eq!(cmd.program, PathBuf::from("/usr/bin/codex"));
        assert_eq!(cmd.args[0], "exec");
        assert!(cmd.args.contains(&"fix bug".to_string()));
    }

    #[test]
    fn codex_full_auto() {
        let detected = mock_detected("codex", "/usr/bin/codex");
        let mut config = base_config("task");
        config.full_auto = true;
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert!(cmd.args.contains(&"--full-auto".to_string()));
    }

    #[test]
    fn codex_proxy_url_sets_env() {
        let detected = mock_detected("codex", "/usr/bin/codex");
        let mut config = base_config("task");
        config.proxy_base_url = Some("http://127.0.0.1:4554".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let env_entry = cmd
            .env
            .iter()
            .find(|(k, _)| k == "OPENAI_BASE_URL")
            .unwrap();
        assert_eq!(env_entry.1, "http://127.0.0.1:4554");
    }

    // -- Gemini --

    #[test]
    fn gemini_base_command() {
        let detected = mock_detected("gemini", "/usr/bin/gemini");
        let config = base_config("write tests");
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert_eq!(cmd.program, PathBuf::from("/usr/bin/gemini"));
        assert!(cmd.args.contains(&"-p".to_string()));
        assert!(cmd.args.contains(&"write tests".to_string()));
    }

    #[test]
    fn gemini_full_auto_adds_yolo() {
        let detected = mock_detected("gemini", "/usr/bin/gemini");
        let mut config = base_config("task");
        config.full_auto = true;
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert!(cmd.args.contains(&"--yolo".to_string()));
    }

    #[test]
    fn gemini_proxy_url_sets_env() {
        let detected = mock_detected("gemini", "/usr/bin/gemini");
        let mut config = base_config("task");
        config.proxy_base_url = Some("http://127.0.0.1:4554".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        // Both gemini base-URL aliases must be pinned to the proxy so neither
        // gemini-cli version can bypass governance.
        for var in ["GEMINI_BASE_URL", "GOOGLE_GEMINI_BASE_URL"] {
            let env_entry = cmd
                .env
                .iter()
                .find(|(k, _)| k == var)
                .unwrap_or_else(|| panic!("expected {var} env entry on gemini launch"));
            assert_eq!(env_entry.1, "http://127.0.0.1:4554");
        }
    }

    #[test]
    fn gemini_model_flag() {
        let detected = mock_detected("gemini", "/usr/bin/gemini");
        let mut config = base_config("task");
        config.model = Some("gemini-2.5-pro".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let model_idx = cmd.args.iter().position(|a| a == "--model").unwrap();
        assert_eq!(cmd.args[model_idx + 1], "gemini-2.5-pro");
    }

    // -- Aider --

    #[test]
    fn aider_base_command() {
        let detected = mock_detected("aider", "/usr/bin/aider");
        let config = base_config("refactor code");
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert_eq!(cmd.program, PathBuf::from("/usr/bin/aider"));
        assert!(cmd.args.contains(&"--yes-always".to_string()));
        assert!(cmd.args.contains(&"--no-auto-commits".to_string()));
        assert!(cmd.args.contains(&"--message".to_string()));
        assert!(cmd.args.contains(&"refactor code".to_string()));
    }

    #[test]
    fn aider_model_flag() {
        let detected = mock_detected("aider", "/usr/bin/aider");
        let mut config = base_config("task");
        config.model = Some("gpt-4o".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let model_idx = cmd.args.iter().position(|a| a == "--model").unwrap();
        assert_eq!(cmd.args[model_idx + 1], "gpt-4o");
    }

    #[test]
    fn aider_proxy_url_sets_env() {
        let detected = mock_detected("aider", "/usr/bin/aider");
        let mut config = base_config("task");
        config.proxy_base_url = Some("http://127.0.0.1:4554".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let env_entry = cmd
            .env
            .iter()
            .find(|(k, _)| k == "OPENAI_API_BASE")
            .unwrap();
        assert_eq!(env_entry.1, "http://127.0.0.1:4554");
    }

    // -- gptme --

    #[test]
    fn gptme_base_command() {
        let detected = mock_detected("gptme", "/usr/bin/gptme");
        let config = base_config("do something");
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert_eq!(cmd.program, PathBuf::from("/usr/bin/gptme"));
        assert!(cmd.args.contains(&"--non-interactive".to_string()));
        assert!(cmd.args.contains(&"do something".to_string()));
    }

    #[test]
    fn gptme_model_flag() {
        let detected = mock_detected("gptme", "/usr/bin/gptme");
        let mut config = base_config("task");
        config.model = Some("gpt-4".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let model_idx = cmd.args.iter().position(|a| a == "--model").unwrap();
        assert_eq!(cmd.args[model_idx + 1], "gpt-4");
    }

    #[test]
    fn gptme_proxy_url_sets_env() {
        let detected = mock_detected("gptme", "/usr/bin/gptme");
        let mut config = base_config("task");
        config.proxy_base_url = Some("http://127.0.0.1:4554".to_string());
        let cmd = build_launch_command(&detected, &config).unwrap();

        let env_entry = cmd
            .env
            .iter()
            .find(|(k, _)| k == "OPENAI_API_BASE")
            .unwrap();
        assert_eq!(env_entry.1, "http://127.0.0.1:4554");
    }

    // -- Extra args --

    #[test]
    fn extra_args_are_appended() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let mut config = base_config("task");
        config.extra_args = vec!["--verbose".to_string(), "--debug".to_string()];
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert!(cmd.args.contains(&"--verbose".to_string()));
        assert!(cmd.args.contains(&"--debug".to_string()));
    }

    #[test]
    fn extra_env_is_included() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let mut config = base_config("task");
        config.extra_env = vec![("MY_VAR".to_string(), "my_val".to_string())];
        let cmd = build_launch_command(&detected, &config).unwrap();

        let env_entry = cmd.env.iter().find(|(k, _)| k == "MY_VAR").unwrap();
        assert_eq!(env_entry.1, "my_val");
    }

    // -- Error cases --

    #[test]
    fn not_installed_returns_error() {
        let mut detected = mock_detected("claude", "/usr/bin/claude");
        detected.installed = false;
        let config = base_config("task");
        let result = build_launch_command(&detected, &config);
        assert!(result.is_err());
    }

    #[test]
    fn unknown_runner_returns_error() {
        let detected = mock_detected("unknown_runner", "/usr/bin/whatever");
        let config = base_config("task");
        let result = build_launch_command(&detected, &config);
        assert!(result.is_err());
    }

    #[test]
    fn working_dir_is_passed_through() {
        let detected = mock_detected("claude", "/usr/bin/claude");
        let mut config = base_config("task");
        config.working_dir = Some(PathBuf::from("/tmp/work"));
        let cmd = build_launch_command(&detected, &config).unwrap();

        assert_eq!(cmd.working_dir, Some(PathBuf::from("/tmp/work")));
    }
}
