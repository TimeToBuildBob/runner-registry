# runner-registry

Detect Claude, Codex, Gemini, Aider, gptme, and other AI runners and build launch commands.

## Release Info

| Field | Value |
|---|---|
| Release wave | 1 |
| Planned release date | 2026-05-22 |
| Owner vehicle | ARF.io |
| License | MIT |
| Usefulness | 5 / 5 |
| Maintenance | Medium |
| Release shape | Rust crate + CLI |

## Why

AI tooling needs to know which local runners are installed, what they support, and how to launch them consistently. `runner-registry` provides static runner descriptors, live probes, capability metadata, and launch command generation.

## Install

```sh
cargo install --path .
```

## Use

This crate is currently library-first. It exposes:

- runner descriptors;
- runner capability flags;
- probe results;
- launch command generation.

## Part Of Engrave

This tool is extracted from Engrave's runner detection and launch adapter work. It stays standalone by default, with optional Engrave adapters reserved for future integration.

## Optional Integration

The `engrave-integration` feature is reserved for future optional adapters. The default build remains standalone.

## License

MIT. The small-tool plan uses MIT for focused developer libraries and CLIs where adoption and embedding matter more than control.

## Hire ARF.io

ARF.io builds governed AI automation for small teams: agent workflow audits, AI coding setup, secure local LLM/CLI integration, custom internal tools, reverse engineering, and production hardening.
