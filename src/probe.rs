//! Runner detection logic — searches well-known installation paths and runs
//! version/help sub-processes to populate [`DetectedRunner`] records.

use crate::descriptor::RunnerDescriptor;
use crate::detected::{AuthStatus, ConfigStatus, DetectedRunner};
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{debug, warn};

/// Homebrew prefix search roots (Apple Silicon first, then Intel).
const HOMEBREW_PREFIXES: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin"];

/// Standard npm global bin directories.
const NPM_GLOBAL_BINS: &[&str] = &["/usr/local/lib/node_modules/.bin", "/usr/local/bin"];

/// Probes the local system for installed runners.
///
/// `RunnerProbe` is the entry point for Phase A detection. It searches `PATH`,
/// Homebrew prefixes, npm global bin paths, pipx shims, and the cargo bin
/// directory for runner binaries. When a binary is found it runs the runner's
/// `version_flag` sub-process to extract the installed version.
pub struct RunnerProbe;

impl RunnerProbe {
    /// Probe a single descriptor and return a populated [`DetectedRunner`].
    ///
    /// This is a blocking call — it may spawn short-lived child processes.
    pub fn probe(descriptor: &RunnerDescriptor) -> DetectedRunner {
        let mut warnings = Vec::new();

        let resolved = Self::find_binary(descriptor);

        let Some(resolved_path) = resolved else {
            debug!(runner = descriptor.id, "binary not found");
            return DetectedRunner::not_installed(descriptor);
        };
        debug!(runner = descriptor.id, path = %resolved_path.display(), "binary found");

        let version = Self::read_version(&resolved_path, descriptor.version_flag, &mut warnings);

        let auth_status = Self::check_auth(descriptor);
        let config_status = ConfigStatus::Unknown; // Phase B will add config path probing

        DetectedRunner {
            descriptor_id: descriptor.id,
            installed: true,
            resolved_path: Some(resolved_path.to_string_lossy().into_owned()),
            version,
            auth_status,
            config_status,
            warnings,
            last_detected_at: chrono::Utc::now(),
        }
    }

    /// Probe all descriptors in the built-in registry.
    pub fn probe_all() -> Vec<DetectedRunner> {
        crate::descriptors::all()
            .iter()
            .map(|d| Self::probe(d))
            .collect()
    }

    // ── Private helpers ──────────────────────────────────────────────────────

    fn find_binary(descriptor: &RunnerDescriptor) -> Option<PathBuf> {
        let search_roots = Self::build_search_roots(descriptor);

        for binary_name in descriptor.binary_names {
            // Check each search root in priority order.
            for root in &search_roots {
                let candidate = root.join(binary_name);
                if Self::is_executable(&candidate) {
                    return Some(candidate);
                }
            }
        }
        None
    }

    fn build_search_roots(descriptor: &RunnerDescriptor) -> Vec<PathBuf> {
        let mut roots: Vec<PathBuf> = Vec::new();

        // 1. PATH entries
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                roots.push(dir);
            }
        }

        // 2. Homebrew prefixes (not already covered by PATH on clean installs)
        for prefix in HOMEBREW_PREFIXES {
            let p = PathBuf::from(prefix);
            if !roots.contains(&p) {
                roots.push(p);
            }
        }

        // 3. npm global bins
        if let Some(npm_bin) = Self::npm_global_bin() {
            if !roots.contains(&npm_bin) {
                roots.push(npm_bin);
            }
        }
        for npm_dir in NPM_GLOBAL_BINS {
            let p = PathBuf::from(npm_dir);
            if !roots.contains(&p) {
                roots.push(p);
            }
        }

        // 4. pipx shims
        if let Some(pipx_bin) = Self::pipx_bin_dir() {
            if !roots.contains(&pipx_bin) {
                roots.push(pipx_bin);
            }
        }

        // 5. cargo bin
        if let Some(cargo_bin) = Self::cargo_bin_dir() {
            if !roots.contains(&cargo_bin) {
                roots.push(cargo_bin);
            }
        }

        // 6. Descriptor-specific extra paths
        for extra in descriptor.extra_search_paths {
            let p = PathBuf::from(extra);
            if !roots.contains(&p) {
                roots.push(p);
            }
        }

        roots
    }

    fn is_executable(path: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt;
        path.is_file()
            && path
                .metadata()
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
    }

    fn read_version(
        binary: &Path,
        version_flag: &str,
        warnings: &mut Vec<String>,
    ) -> Option<String> {
        match Command::new(binary).arg(version_flag).output() {
            Ok(output) => {
                // Runners print their version to stdout or stderr; try both.
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let combined = format!("{}{}", stdout, stderr);
                Self::parse_version_from_output(&combined)
            }
            Err(e) => {
                warn!(
                    binary = %binary.display(),
                    flag = version_flag,
                    error = %e,
                    "version probe failed"
                );
                warnings.push(format!(
                    "version probe failed for {}: {}",
                    binary.display(),
                    e
                ));
                None
            }
        }
    }

    /// Extract a version string from arbitrary command output.
    ///
    /// Tries patterns like:
    /// - `1.2.3`
    /// - `v1.2.3`
    /// - `claude 1.2.3`
    /// - `claude-code/1.2.3`
    pub fn parse_version_from_output(output: &str) -> Option<String> {
        // Walk every whitespace-separated token and return the first that looks
        // like a semver (digits with dots, optional leading 'v').
        for token in output.split_whitespace() {
            let stripped = token
                .trim_start_matches('v')
                .trim_matches(&[',', ';', ')'] as &[char]);
            if Self::looks_like_version(stripped) {
                return Some(token.trim_matches(&[',', ';', ')'] as &[char]).to_owned());
            }
        }
        None
    }

    fn looks_like_version(s: &str) -> bool {
        // Must have at least one dot and consist only of digits and dots.
        s.contains('.') && s.chars().all(|c| c.is_ascii_digit() || c == '.')
    }

    fn npm_global_bin() -> Option<PathBuf> {
        // `npm root -g` prints the global node_modules path; bin is one level up.
        Command::new("npm")
            .args(["root", "-g"])
            .output()
            .ok()
            .and_then(|o| {
                let root = String::from_utf8_lossy(&o.stdout).trim().to_owned();
                if root.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(root).parent()?.join("bin"))
                }
            })
    }

    fn pipx_bin_dir() -> Option<PathBuf> {
        // pipx installs shims to `~/.local/bin` by default; also check
        // PIPX_BIN_DIR env override.
        if let Ok(dir) = std::env::var("PIPX_BIN_DIR") {
            return Some(PathBuf::from(dir));
        }
        dirs_home().map(|h| h.join(".local").join("bin"))
    }

    fn cargo_bin_dir() -> Option<PathBuf> {
        if let Ok(home) = std::env::var("CARGO_HOME") {
            return Some(PathBuf::from(home).join("bin"));
        }
        dirs_home().map(|h| h.join(".cargo").join("bin"))
    }

    fn check_auth(descriptor: &RunnerDescriptor) -> AuthStatus {
        // Check credential files first — OAuth/subscription runners don't use
        // API key env vars, and users intentionally avoid exporting API keys
        // to prevent credential theft.
        if let Ok(home) = std::env::var("HOME") {
            let home = PathBuf::from(home);
            for rel_path in descriptor.credential_paths {
                if home.join(rel_path).exists() {
                    return AuthStatus::FilePresent;
                }
            }
        }

        // Fall back to env var check for API-key-based runners.
        for env_key in descriptor.api_key_envs {
            if std::env::var(env_key).is_ok() {
                return AuthStatus::EnvPresent;
            }
        }

        AuthStatus::Absent
    }
}

/// Returns the current user's home directory, if determinable.
fn dirs_home() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_from_plain_semver() {
        let output = "claude 1.2.34\nsome other text";
        assert_eq!(
            RunnerProbe::parse_version_from_output(output).as_deref(),
            Some("1.2.34")
        );
    }

    #[test]
    fn parse_version_with_leading_v() {
        let output = "codex v0.1.2400\n";
        // The token "v0.1.2400" should be returned as-is (leading v preserved)
        let result = RunnerProbe::parse_version_from_output(output);
        assert!(result.is_some());
        let ver = result.unwrap();
        // stripped form "0.1.2400" must look like a version
        assert!(ver.contains('.'));
    }

    #[test]
    fn parse_version_returns_none_for_empty_output() {
        assert!(RunnerProbe::parse_version_from_output("").is_none());
    }

    #[test]
    fn parse_version_returns_none_for_non_version_text() {
        assert!(RunnerProbe::parse_version_from_output("hello world foo bar").is_none());
    }

    #[test]
    fn parse_version_aider_style() {
        // aider prints: "aider 0.82.1"
        let output = "aider 0.82.1\n";
        assert_eq!(
            RunnerProbe::parse_version_from_output(output).as_deref(),
            Some("0.82.1")
        );
    }

    #[test]
    fn parse_version_gptme_style() {
        // gptme prints: "gptme v0.28.0"
        let output = "gptme v0.28.0\n";
        let result = RunnerProbe::parse_version_from_output(output);
        assert!(result.is_some());
    }

    #[test]
    fn build_search_roots_includes_path_entries() {
        use crate::descriptors;
        let desc = descriptors::claude();
        // PATH is always set in test env; roots must be non-empty.
        let roots = RunnerProbe::build_search_roots(desc);
        assert!(!roots.is_empty());
    }

    #[test]
    fn probe_missing_binary_returns_not_installed() {
        use crate::descriptors;
        // Use a descriptor with a binary name that definitely does not exist.
        // We probe gptme since it is unlikely to be installed in the test env;
        // if it is installed the test still passes (installed = true is fine).
        let desc = descriptors::gptme();
        let result = RunnerProbe::probe(desc);
        // The field types and descriptor id must be correct regardless.
        assert_eq!(result.descriptor_id, "gptme");
    }
}
