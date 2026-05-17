//! Runner Registry — detection, capability matrix, and launch adapters for
//! Engrave-governed agent runners.
//!
//! # Overview
//!
//! This crate provides the static descriptor table for known CLI agent runners
//! (Claude Code, Codex CLI, Gemini CLI, Aider, gptme, …), a probe engine that
//! searches well-known installation paths and runs version/help sub-processes,
//! and the resulting [`DetectedRunner`] records that the rest of AgentInterposer
//! uses to build governed launch commands.
//!
//! Phase A implements:
//! - [`RunnerDescriptor`] — static per-runner metadata
//! - [`DetectedRunner`] — live probe result
//! - [`RunnerCapability`] — normalised capability flags
//! - [`RunnerProbe`] — detection logic
//! - Built-in descriptors for Claude Code, Codex CLI, Gemini CLI, Aider, gptme
//!
//! Phase B adds:
//! - [`LaunchConfig`] — caller-supplied launch parameters
//! - [`LaunchCommand`] — fully-resolved command for process spawning
//! - [`build_launch_command`] — per-runner command generation

pub mod capabilities;
pub mod descriptor;
pub mod descriptors;
pub mod detected;
pub mod launch;
pub mod probe;

pub use capabilities::RunnerCapability;
pub use descriptor::{InstallSource, RunnerDescriptor};
pub use detected::{AuthStatus, ConfigStatus, DetectedRunner};
pub use launch::{build_launch_command, LaunchCommand, LaunchConfig, LaunchError};
pub use probe::RunnerProbe;
