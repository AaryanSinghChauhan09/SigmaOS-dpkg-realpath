# SigmaOS-dpkg-realpath Component Wiki

dpkg-realpath-compatible userspace path canonicalizer with root prefix

## Overview

SigmaOS-dpkg-realpath is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** beta

**Provides:** `dpkg-realpath`, `sigmaos-dpkg-realpath`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test; 51/51 differential scenarios vs real dpkg-realpath 1.22.6; tests/build-deb.sh PASS

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** realpath(1) stderr passthrough for option-looking --root values

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
