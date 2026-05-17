//! Built-in static descriptors for Tier-1 agent runners.
//!
//! Each function returns a `&'static RunnerDescriptor`.  The `all()` function
//! returns a slice of every built-in descriptor so probe loops do not need to
//! name them individually.

mod aider;
mod claude;
mod codex;
mod gemini;
mod gptme;

pub use aider::AIDER;
pub use claude::CLAUDE;
pub use codex::CODEX;
pub use gemini::GEMINI;
pub use gptme::GPTME;

use crate::descriptor::RunnerDescriptor;

/// Return a reference to the Claude Code descriptor.
pub fn claude() -> &'static RunnerDescriptor {
    &CLAUDE
}

/// Return a reference to the Codex CLI descriptor.
pub fn codex() -> &'static RunnerDescriptor {
    &CODEX
}

/// Return a reference to the Gemini CLI descriptor.
pub fn gemini() -> &'static RunnerDescriptor {
    &GEMINI
}

/// Return a reference to the Aider descriptor.
pub fn aider() -> &'static RunnerDescriptor {
    &AIDER
}

/// Return a reference to the gptme descriptor.
pub fn gptme() -> &'static RunnerDescriptor {
    &GPTME
}

/// All built-in descriptors in detection-priority order.
pub fn all() -> &'static [&'static RunnerDescriptor] {
    static ALL: &[&RunnerDescriptor] = &[&CLAUDE, &CODEX, &GEMINI, &AIDER, &GPTME];
    ALL
}
