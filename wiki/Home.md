# SigmaOS-dpkg-realpath

dpkg-realpath-compatible userspace path canonicalizer with root prefix

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `dpkg-realpath`, `sigmaos-dpkg-realpath`
- **Depends on:** none declared
- **Test evidence:** `cargo test; 51/51 differential scenarios vs real dpkg-realpath 1.22.6; tests/build-deb.sh PASS`
- **Next milestone:** realpath(1) stderr passthrough for option-looking --root values

## Overview

`dpkg-realpath`-compatible userspace pathname canonicalizer with an
optional root directory (`--instdir`/`--root`/`DPKG_ROOT`), `-z` NUL
output, and the reference tool's exact diagnostics and exit codes.

## Usage

```
dpkg-realpath [<option>...] <pathname>
  -z, --zero                end output line with NUL, not newline
      --instdir <dir>       set the root directory
      --root <dir>          set the root directory
      --version             show the version
  -?, --help                show this help message
```

## Fidelity

Differential-verified against the reference `dpkg-realpath` 1.22.6:
51/51 scenarios byte-identical including symlink loops (>25 → fatal),
root-prefix rejection, `..` clamping, `--` operand handling, and the
shell `shift` overflow diagnostic.

## Build & Test

```sh
cargo build && cargo test
cargo clippy -- -D warnings && cargo fmt --check
```

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-dpkg-realpath_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS Debian overlay
(`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-dpkg-realpath` — never the upstream archive name — so
it cannot collide with the corresponding Debian package.
`tests/build-deb.sh` verifies the package. Flags: `--debug`,
`--output=DIR`, `--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## What's next

- Declared next milestone: realpath(1) stderr passthrough for option-looking --root values
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-realpath)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
