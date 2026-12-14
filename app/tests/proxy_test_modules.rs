// app/tests/proxy_test_modules.rs
//
// build.rs generates the list of proxy test modules from
// tests/proxy_*/mod.rs; src/proxy/mod.rs only includes it. These checks
// keep the list complete and keep per-feature declarations out of
// src/proxy/mod.rs.

use std::path::PathBuf;

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/proxy_test_modules.rs"));
const PROXY_MOD: &str = include_str!("../src/proxy/mod.rs");
const README: &str = include_str!("README.md");

/// Directories `tests/proxy_*/` that hold a `mod.rs`, sorted by name.
fn proxy_test_dirs() -> Vec<String> {
    let tests = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut dirs: Vec<String> = std::fs::read_dir(&tests)
        .expect("tests/ is readable")
        .flatten()
        .filter(|e| e.path().join("mod.rs").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.starts_with("proxy_"))
        .collect();
    dirs.sort();
    dirs
}

#[test]
fn every_proxy_test_dir_is_in_the_generated_list() {
    let dirs = proxy_test_dirs();
    assert!(dirs.len() >= 14, "expected the existing proxy test dirs");
    for dir in &dirs {
        let module = format!("mod {}_integration;", dir.strip_prefix("proxy_").unwrap());
        assert!(GENERATED.contains(&module), "missing `{module}` for tests/{dir}");
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join(dir)
            .join("mod.rs");
        let attr = format!("#[path = {:?}]", path.to_str().unwrap());
        assert!(GENERATED.contains(&attr), "missing `{attr}` for tests/{dir}");
    }
}

#[test]
fn generated_list_is_sorted_gated_and_absolute() {
    let paths: Vec<&str> = GENERATED
        .lines()
        .filter(|l| l.starts_with("#[path = "))
        .collect();
    assert_eq!(paths.len(), proxy_test_dirs().len());
    let mut sorted = paths.clone();
    sorted.sort();
    assert_eq!(paths, sorted, "module list must be sorted by directory");
    for line in GENERATED.lines().filter(|l| l.starts_with("#[path = ")) {
        assert!(line.starts_with("#[path = \"/"), "path must be absolute: {line}");
    }
    let gates = GENERATED
        .lines()
        .filter(|l| l.contains("#[cfg(all(test, feature = \"testcontainer\"))]"))
        .count();
    assert_eq!(gates, paths.len(), "every module needs the cfg gate");
    assert!(!GENERATED.contains("fork_test"));
}

#[test]
fn proxy_mod_only_includes_the_generated_list() {
    assert!(
        PROXY_MOD.contains("include!(concat!(env!(\"OUT_DIR\"), \"/proxy_test_modules.rs\"));"),
        "proxy/mod.rs must include the generated list"
    );
    assert!(!PROXY_MOD.contains("tests/proxy_"), "no per-feature declarations");
    assert!(!PROXY_MOD.contains("fork_test"));
    assert!(PROXY_MOD.contains("mod integration;"));
    assert!(PROXY_MOD.contains("pub mod schema_fallback;"));
}

#[test]
fn readme_no_longer_mentions_fork_test() {
    assert!(!README.contains("fork_test"));
    assert!(README.contains("proxy_"));
}
