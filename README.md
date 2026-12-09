# SigmaOS-dpkg-realpath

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
