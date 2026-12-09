#![forbid(unsafe_code)]
//! dpkg-realpath library — userspace pathname canonicalization with an
//! optional root prefix, mirroring the reference shell implementation:
//! relative paths resolve against the process cwd, `.`/`..` collapse,
//! symlinks resolve (max 25 levels) with absolute targets resetting to
//! the root, `..` clamps at the root, and the root prefix is stripped
//! from the printed result.

use std::fs;
use std::path::Path;

/// Program name used in diagnostics.
pub const PROG: &str = "dpkg-realpath";

/// Options mirroring the reference script's argument handling.
#[derive(Debug, Default)]
pub struct Options {
    /// `-z`/`--zero`: NUL-terminated output.
    pub zero: bool,
    /// `--instdir`/`--root`/`DPKG_ROOT`: root directory prefix.
    pub root: Option<String>,
    /// `--` consumed a literal pathname operand.
    pub end_opts: bool,
}

/// A diagnostic event: usage errors print a help hint, plain errors don't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    /// `badusage`: message + blank line + help hint, exit 1.
    Usage(String),
    /// `error`: message only, exit 1.
    Error(String),
}

/// Outcome of a canonicalization run.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Canonicalized pathname to print (without trailing newline — the
    /// caller appends `\n` or `\0`).
    pub path: Option<String>,
    /// Fatal diagnostic, if any.
    pub error: Option<Diagnostic>,
}

impl Outcome {
    pub fn exit_code(&self) -> i32 {
        if self.error.is_some() {
            1
        } else {
            0
        }
    }
}

/// Normalize the root directory the way the reference does:
/// `realpath(1)` resolution; failure (e.g. nonexistent dir) yields an
/// empty root; literal "/" also collapses to empty.
pub fn normalize_root(root: &str) -> String {
    let r = fs::canonicalize(root)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    if r == "/" {
        String::new()
    } else {
        r
    }
}

/// Canonicalize `pathname` under `root` (already normalized).
/// Returns Err(message) for the two fatal conditions.
pub fn canonicalize(pathname: &str, root: &str) -> Result<String, String> {
    // The reference rejects a pathname that literally starts with the
    // root string (prefix compare, not component-aware).
    if !root.is_empty() && pathname.starts_with(root) {
        return Err(format!("link '{pathname}' includes root prefix '{root}'"));
    }

    let mut src = pathname.to_string();
    // Relative path: prepend cwd, then strip the root prefix if present.
    if !src.starts_with('/') {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        src = format!("{cwd}/{src}");
        if !root.is_empty() && src.starts_with(root) {
            src = src[root.len()..].to_string();
        }
    }
    // Remove all leading slashes.
    while let Some(rest) = src.strip_prefix('/') {
        src = rest.to_string();
    }

    let mut result = root.to_string();
    let mut loop_count = 0usize;

    while !src.is_empty() {
        // First component up to the next '/'.
        let (prefix, rest) = match src.find('/') {
            Some(i) => (src[..i].to_string(), src[i..].to_string()),
            None => (src.clone(), String::new()),
        };
        // Remove component and any following slashes.
        src = rest.trim_start_matches('/').to_string();

        if prefix == "." {
            continue;
        } else if prefix == ".." {
            // Go up one directory, clamped at root.
            if let Some(i) = result.rfind('/') {
                result.truncate(i);
            } else {
                result.clear();
            }
            if !root.is_empty() && !result.starts_with(root) {
                result = root.to_string();
            }
        } else {
            let candidate = format!("{result}/{prefix}");
            if Path::new(&candidate).is_symlink() {
                loop_count += 1;
                if loop_count > 25 {
                    return Err("too many levels of symbolic links".to_string());
                }
                let dst = fs::read_link(&candidate)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();
                if dst.starts_with('/') {
                    // Absolute target: reset to root and reprocess.
                    result = root.to_string();
                }
                // src = "$dst${src:+/$src}" — join with '/' only when
                // src is non-empty; src already has no leading slashes.
                src = if src.is_empty() {
                    dst
                } else {
                    format!("{dst}/{src}")
                };
                while let Some(r) = src.strip_prefix('/') {
                    src = r.to_string();
                }
            } else {
                result = candidate;
            }
        }
    }

    // Strip the root prefix from the result.
    let out = if !root.is_empty() && result.starts_with(root) {
        result[root.len()..].to_string()
    } else {
        result
    };
    Ok(if out.is_empty() { "/".to_string() } else { out })
}

/// Render a diagnostic the way the reference helpers do.
pub fn render_diagnostic(d: &Diagnostic) -> String {
    match d {
        Diagnostic::Usage(msg) => {
            format!("{PROG}: error: {msg}\n\nUse '{PROG} --help' for program usage information.\n")
        }
        Diagnostic::Error(msg) => format!("{PROG}: error: {msg}\n"),
    }
}
