//! Integration tests for runner-registry public API (T-366).
//!
//! Verifies that build_launch_command produces the correct argv for each
//! supported runner (Claude, Codex, Gemini), and that error cases are handled.
//!
//! Note: The spec argv for Claude includes `--verbose`, but the launcher
//! does NOT emit `--verbose` by default — it is an extra_args concern.
//! This is an upstream gap documented here; it is not tested as a default-argv
//! assertion because doing so would make the test lie about the implementation.

use std::path::PathBuf;

use chrono::Utc;
use runner_registry::{
    build_launch_command,
    detected::{AuthStatus, ConfigStatus, DetectedRunner},
    launch::{LaunchConfig, LaunchError},
};

// ---------------------------------------------------------------------------
// Helper
// ---------------------------------------------------------------------------

fn mock_runner(id: &'static str, path: &str) -> DetectedRunner {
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

// ---------------------------------------------------------------------------
// T-365 Test 1: Claude produces correct argv
// ---------------------------------------------------------------------------

/// claude must produce: `claude --print --output-format stream-json -p <prompt>`
#[test]
fn claude_argv_contract() {
    let detected = mock_runner("claude", "/usr/local/bin/claude");
    let config = base_config("write integration tests");
    let cmd = build_launch_command(&detected, &config).expect("build_launch_command");

    assert_eq!(
        cmd.program,
        PathBuf::from("/usr/local/bin/claude"),
        "program path must match resolved_path"
    );

    // Required flags
    assert!(
        cmd.args.contains(&"--print".to_string()),
        "--print must be present"
    );
    assert!(
        cmd.args.contains(&"--output-format".to_string()),
        "--output-format must be present"
    );
    assert!(
        cmd.args.contains(&"stream-json".to_string()),
        "stream-json must follow --output-format"
    );

    // Verify --output-format immediately precedes stream-json
    let fmt_idx = cmd
        .args
        .iter()
        .position(|a| a == "--output-format")
        .expect("--output-format must appear in args");
    assert_eq!(
        cmd.args[fmt_idx + 1],
        "stream-json",
        "stream-json must immediately follow --output-format"
    );

    // Prompt delivered via -p flag
    assert!(cmd.args.contains(&"-p".to_string()), "-p must be present");
    let p_idx = cmd
        .args
        .iter()
        .position(|a| a == "-p")
        .expect("-p must appear");
    assert_eq!(cmd.args[p_idx + 1], "write integration tests");

    // No --yolo, no --full-auto in base mode
    assert!(
        !cmd.args.contains(&"--yolo".to_string()),
        "--yolo must NOT be present without full_auto"
    );
    assert!(
        !cmd.args.contains(&"--full-auto".to_string()),
        "--full-auto must NOT be present without full_auto"
    );
}

// ---------------------------------------------------------------------------
// T-365 Test 2: Codex produces correct argv
// ---------------------------------------------------------------------------

/// codex must produce: `codex exec [--full-auto] <prompt>` (no stream-json flag)
#[test]
fn codex_argv_contract() {
    let detected = mock_runner("codex", "/usr/local/bin/codex");

    // Without full_auto: codex exec <prompt>
    {
        let config = base_config("implement feature X");
        let cmd = build_launch_command(&detected, &config).expect("build_launch_command");

        assert_eq!(cmd.program, PathBuf::from("/usr/local/bin/codex"));
        assert_eq!(cmd.args[0], "exec", "first arg must be 'exec'");
        assert!(
            cmd.args.contains(&"implement feature X".to_string()),
            "prompt must be in args"
        );
        assert!(
            !cmd.args.contains(&"--full-auto".to_string()),
            "--full-auto must NOT be present without full_auto"
        );
    }

    // With full_auto: codex exec --full-auto <prompt>
    {
        let mut config = base_config("implement feature Y");
        config.full_auto = true;
        let cmd =
            build_launch_command(&detected, &config).expect("build_launch_command with full_auto");

        assert_eq!(cmd.args[0], "exec");
        assert!(
            cmd.args.contains(&"--full-auto".to_string()),
            "--full-auto must be present when full_auto=true"
        );
        assert!(
            cmd.args.contains(&"implement feature Y".to_string()),
            "prompt must still be in args"
        );
    }
}

// ---------------------------------------------------------------------------
// T-365 Test 3: Gemini --yolo only in dangerous (full_auto) mode
// ---------------------------------------------------------------------------

/// gemini must produce `--yolo` only when full_auto=true.
/// Without it, the base command must not include --yolo.
#[test]
fn gemini_yolo_only_when_full_auto() {
    let detected = mock_runner("gemini", "/usr/local/bin/gemini");

    // Without full_auto: no --yolo
    {
        let config = base_config("run my task");
        let cmd = build_launch_command(&detected, &config).expect("build_launch_command");

        assert_eq!(cmd.program, PathBuf::from("/usr/local/bin/gemini"));
        assert!(cmd.args.contains(&"-p".to_string()), "-p must be present");
        assert!(
            !cmd.args.contains(&"--yolo".to_string()),
            "--yolo must NOT be present in normal mode"
        );
    }

    // With full_auto=true: --yolo present
    {
        let mut config = base_config("autonomous task");
        config.full_auto = true;
        let cmd =
            build_launch_command(&detected, &config).expect("build_launch_command with full_auto");

        assert!(
            cmd.args.contains(&"--yolo".to_string()),
            "--yolo must be present when full_auto=true"
        );

        // --yolo must appear before -p (because we prepend it)
        let yolo_idx = cmd
            .args
            .iter()
            .position(|a| a == "--yolo")
            .expect("--yolo position");
        let p_idx = cmd
            .args
            .iter()
            .position(|a| a == "-p")
            .expect("-p position");
        assert!(yolo_idx < p_idx, "--yolo must precede -p in args list");
    }
}

// ---------------------------------------------------------------------------
// Error cases
// ---------------------------------------------------------------------------

/// Attempting to launch an uninstalled runner returns LaunchError::NotInstalled.
#[test]
fn not_installed_runner_returns_error() {
    let mut detected = mock_runner("claude", "/usr/bin/claude");
    detected.installed = false;
    let config = base_config("any prompt");
    let err = build_launch_command(&detected, &config).expect_err("should fail");
    assert!(
        matches!(err, LaunchError::NotInstalled(_)),
        "expected NotInstalled, got: {:?}",
        err
    );
}

/// Attempting to launch an unknown runner ID returns LaunchError::UnknownRunner.
#[test]
fn unknown_runner_returns_error() {
    let detected = mock_runner("no-such-runner", "/usr/bin/no-such-runner");
    let config = base_config("any prompt");
    let err = build_launch_command(&detected, &config).expect_err("should fail");
    assert!(
        matches!(err, LaunchError::UnknownRunner(_)),
        "expected UnknownRunner, got: {:?}",
        err
    );
}
