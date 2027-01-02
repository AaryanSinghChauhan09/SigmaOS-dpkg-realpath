#![forbid(unsafe_code)]

//! dpkg-realpath CLI — drop-in compatible with the reference script.

use sigmaos_dpkg_realpath as dr;
use std::process::ExitCode;

const USAGE: &str = "Usage: dpkg-realpath [<option>...] <pathname>

Options:
  -z, --zero                   end output line with NUL, not newline.
      --instdir <directory>    set the root directory.
      --root <directory>       set the root directory.
      --version                show the version.
  -?, --help                   show this help message.
";

const VERSION: &str = "Debian dpkg-realpath version 1.22.6.

This is free software; see the GNU General Public License version 2 or
later for copying conditions. There is NO warranty.
";

/// The reference is a shell script: a `shift` past the last argument
/// aborts with the shell's own diagnostic (script line number included)
/// and status 2.
fn shift_overflow(argv0: &str) -> i32 {
    eprintln!("{argv0}: 162: shift: can't shift that many");
    2
}

fn badusage(msg: &str) -> i32 {
    eprintln!("{}: error: {msg}", dr::PROG);
    eprintln!();
    eprintln!("Use '{0} --help' for program usage information.", dr::PROG);
    1
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    let argv0 = argv
        .first()
        .cloned()
        .unwrap_or_else(|| dr::PROG.to_string());
    let args: Vec<String> = argv.iter().skip(1).cloned().collect();

    let mut opts = dr::Options::default();
    // DPKG_ROOT env var seeds the root; --root/--instdir override it.
    if let Ok(env_root) = std::env::var("DPKG_ROOT") {
        if !env_root.is_empty() {
            opts.root = Some(env_root);
        }
    }
    let mut pathname: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-z" | "--zero" => opts.zero = true,
            "--instdir" | "--root" => {
                if i + 1 >= args.len() {
                    return ExitCode::from(shift_overflow(&argv0) as u8);
                }
                i += 1;
                opts.root = Some(args[i].clone());
            }
            _ if a.starts_with("--instdir=") => {
                opts.root = Some(a["--instdir=".len()..].to_string());
            }
            _ if a.starts_with("--root=") => {
                opts.root = Some(a["--root=".len()..].to_string());
            }
            "--version" => {
                print!("{VERSION}");
                return ExitCode::SUCCESS;
            }
            "--help" | "-?" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--" => {
                // The reference consumes the NEXT argument as the
                // pathname, then keeps parsing the rest as options.
                if i + 1 >= args.len() {
                    return ExitCode::from(shift_overflow(&argv0) as u8);
                }
                i += 1;
                pathname = Some(args[i].clone());
            }
            _ if a.starts_with('-') => {
                return ExitCode::from(badusage(&format!("unknown option: {a}")) as u8);
            }
            _ => pathname = Some(a.to_string()),
        }
        i += 1;
    }

    let Some(path) = pathname else {
        // Empty-string pathname hits the same "missing pathname" error.
        return ExitCode::from(badusage("missing pathname") as u8);
    };
    if path.is_empty() {
        return ExitCode::from(badusage("missing pathname") as u8);
    }

    // Normalize root: realpath(1) resolution; "/" collapses to empty.
    let root = opts
        .root
        .as_deref()
        .map(dr::normalize_root)
        .unwrap_or_default();

    match dr::canonicalize(&path, &root) {
        Ok(out) => {
            if opts.zero {
                print!("{out}\0");
            } else {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("{}: error: {msg}", dr::PROG);
            ExitCode::FAILURE
        }
    }
}
