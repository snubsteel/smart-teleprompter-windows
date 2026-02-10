# Project: smart-teleprompter-windows

## Goal (MVP)

- A Windows teleprompter app with:
  - script editor + prompter view
  - classic auto-scroll
  - hotkeys (start/stop, speed up/down)
- No voice-follow in MVP.

## Repo layout

- teleprompter-ui/ WPF (.NET)
- teleprompter-core/ Rust workspace (engine; no UI)
- docs/ notes + design
- scripts/ dev scripts

## Rules for Codex

- Make small commits. One commit per task.
- After changes, run relevant commands and paste the output.
- Don’t add new dependencies unless you explain why.
- Prefer boring, stable approaches.
- Keep Windows-first paths (PowerShell/Git Bash notes ok).
- No network calls in code. No telemetry.

## Commands to run when relevant

- Rust: cargo fmt, cargo clippy, cargo test
- UI: dotnet build, dotnet test (if tests exist)
