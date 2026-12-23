# AGENTS.md — SigmaOS-dpkg-realpath

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- Faithful port of the reference POSIX-shell canonicalizer: relative
  paths resolve against cwd, `.`/`..` collapse, symlinks resolve with a
  25-level loop guard, absolute symlink targets reset to root, `..`
  clamps at root, root prefix stripped from output.
- Root from `--instdir`/`--root`/`=`-forms/`DPKG_ROOT` env, normalized
  via canonicalize (failure or "/" → empty root).
- Root-prefix rejection is a literal string prefix compare
  (`/root2/x` is rejected under `/root`).
- `--` consumes the next arg literally as pathname; parsing continues.
  Missing option values and trailing `--` reproduce the shell's
  `shift: can't shift that many` diagnostic, exit 2.
- Differential-verified: 51/51 scenarios identical vs real
  dpkg-realpath 1.22.6 (stdout/stderr/rc).

## Repository Skill

- Read `.agents/skills/sigmaos-dpkg-realpath-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
