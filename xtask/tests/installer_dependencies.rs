use std::process::Command;

#[test]
fn installer_libraries_are_direct_dependencies_only_on_macos_and_in_tests() {
    for (target, edges, expected) in [
        ("x86_64-unknown-linux-gnu", "normal", false),
        ("x86_64-unknown-linux-gnu", "normal,dev", true),
        #[cfg(target_os = "macos")]
        ("aarch64-apple-darwin", "normal", true),
    ] {
        let output = Command::new(env!("CARGO"))
            .args([
                "tree",
                "--locked",
                "--offline",
                "--depth",
                "1",
                "--prefix",
                "none",
                "--target",
                target,
                "--edges",
                edges,
                "-p",
                "xtask",
            ])
            .output()
            .expect("read the direct dependency graph");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let graph = String::from_utf8(output.stdout).expect("read Cargo output");
        for name in ["ring", "x509-cert"] {
            assert_eq!(
                graph
                    .lines()
                    .any(|line| line.split_whitespace().next() == Some(name)),
                expected,
                "{name} for {target} with {edges} dependencies"
            );
        }
    }
}
