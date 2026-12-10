use sigmaos_dpkg_realpath as dr;
use std::fs;
use std::os::unix::fs::symlink;

fn fixture() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "dprp-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("etc")).unwrap();
    fs::create_dir_all(d.join("usr/lib")).unwrap();
    fs::create_dir_all(d.join("usr/bin")).unwrap();
    fs::create_dir_all(d.join("sub")).unwrap();
    symlink("../lib/x", d.join("usr/bin/tool")).unwrap();
    symlink("/etc/hostname", d.join("abslink")).unwrap();
    symlink("reltarget", d.join("rellink")).unwrap();
    symlink("sub", d.join("dirlink")).unwrap();
    d
}

#[test]
fn arranges_acts_and_asserts_basic_canonicalization() {
    // Arrange
    let root = fixture();
    let r = root.to_string_lossy().to_string();

    // Act + Assert: dot/dotdot collapse, duplicate slashes
    assert_eq!(
        dr::canonicalize("/usr//bin/./tool", &r).unwrap(),
        "/usr/lib/x"
    );
    assert_eq!(
        dr::canonicalize("/usr/bin/tool/../hostname", &r).unwrap(),
        "/usr/lib/hostname"
    );
    assert_eq!(
        dr::canonicalize("/../../etc/passwd", &r).unwrap(),
        "/etc/passwd"
    );
    assert_eq!(dr::canonicalize("/", &r).unwrap(), "/");
    assert_eq!(
        dr::canonicalize("/nonexistent/deep", &r).unwrap(),
        "/nonexistent/deep"
    );
}

#[test]
fn arranges_acts_and_asserts_symlink_resolution() {
    // Arrange
    let root = fixture();
    let r = root.to_string_lossy().to_string();

    // Act + Assert: relative, absolute, and dir-link + .. cases
    assert_eq!(dr::canonicalize("/usr/bin/tool", &r).unwrap(), "/usr/lib/x");
    assert_eq!(dr::canonicalize("/abslink", &r).unwrap(), "/etc/hostname");
    assert_eq!(dr::canonicalize("/rellink", &r).unwrap(), "/reltarget");
    assert_eq!(
        dr::canonicalize("/dirlink/../etc/hostname", &r).unwrap(),
        "/etc/hostname"
    );
}

#[test]
fn arranges_acts_and_asserts_root_prefix_rejection() {
    // Arrange
    let root = fixture();
    let r = root.to_string_lossy().to_string();
    let inside = format!("{r}/etc/hostname");

    // Act + Assert: literal prefix compare (component-unaware)
    let err = dr::canonicalize(&inside, &r).unwrap_err();
    assert!(err.contains("includes root prefix"));
    let sibling = format!("{r}2/x");
    let err2 = dr::canonicalize(&sibling, &r).unwrap_err();
    assert!(err2.contains("includes root prefix"));
}

#[test]
fn arranges_acts_and_asserts_symlink_loop_limit() {
    // Arrange
    let root = fixture();
    let r = root.to_string_lossy().to_string();
    let l1 = root.join("loop1");
    let l2 = root.join("loop2");
    symlink("loop1", &l1).unwrap();
    symlink("loop2", &l2).unwrap();

    // Act + Assert: >25 levels -> fatal error
    let err = dr::canonicalize("/loop1", &r).unwrap_err();
    assert_eq!(err, "too many levels of symbolic links");
}

#[test]
fn arranges_acts_and_asserts_normalize_root() {
    // Arrange
    let root = fixture();
    let r = root.to_string_lossy().to_string();

    // Act + Assert: canonicalize resolves; missing -> empty; "/" -> empty
    assert_eq!(
        dr::normalize_root(&r),
        fs::canonicalize(&root).unwrap().to_string_lossy()
    );
    assert_eq!(dr::normalize_root("/definitely/not/here"), "");
    assert_eq!(dr::normalize_root("/"), "");
}

#[test]
fn arranges_acts_and_asserts_binary_existing_path_resolves() {
    // Arrange: use the CLI binary to canonicalize /tmp (always exists)
    let bin = env!("CARGO_BIN_EXE_dpkg-realpath");
    // Act
    let out = std::process::Command::new(bin)
        .arg("/tmp")
        .output()
        .unwrap();
    // Assert: exits 0 and prints a path ending with newline
    assert!(out.status.success(), "resolving /tmp should succeed");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.ends_with('\n'),
        "output should end with newline: {:?}",
        stdout
    );
    assert!(!stdout.trim().is_empty(), "output should not be empty");
}

#[test]
fn arranges_acts_and_asserts_binary_zero_flag_ends_with_nul() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_dpkg-realpath");
    // Act: -z flag causes output to end with NUL instead of newline
    let out = std::process::Command::new(bin)
        .args(["-z", "/tmp"])
        .output()
        .unwrap();
    // Assert
    assert!(out.status.success());
    assert!(
        out.stdout.last() == Some(&0u8),
        "output should end with NUL byte"
    );
    assert!(
        out.stdout.last() != Some(&b'\n'),
        "output should not end with newline when -z is set"
    );
}

#[test]
fn arranges_acts_and_asserts_binary_help_flag() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_dpkg-realpath");
    // Act
    let out = std::process::Command::new(bin)
        .arg("--help")
        .output()
        .unwrap();
    // Assert: exits 0 and prints usage
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("Usage: dpkg-realpath"),
        "help output: {stdout}"
    );
}

#[test]
fn arranges_acts_and_asserts_binary_unknown_flag_exits_nonzero() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_dpkg-realpath");
    // Act
    let out = std::process::Command::new(bin)
        .arg("--no-such-flag")
        .output()
        .unwrap();
    // Assert: unknown flag causes nonzero exit
    assert!(
        !out.status.success(),
        "unknown flag should cause nonzero exit"
    );
}
