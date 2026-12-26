#[test]
fn duplicate_exceptions_must_be_pinned_explained_and_current() {
    let policy: toml::Value = toml::from_str(include_str!("../deny.toml")).unwrap();
    let bans = &policy["bans"];
    assert_eq!(bans["multiple-versions"].as_str(), Some("deny"));
    let recipe = include_str!("../../justfile")
        .split_once("\ncheck-dependencies:\n")
        .unwrap()
        .1
        .lines()
        .next()
        .unwrap();
    for lint in ["unmatched-skip", "unnecessary-skip"] {
        assert!(recipe.contains(&format!("-D {lint}")));
    }
    let lock: toml::Value = toml::from_str(include_str!("../../Cargo.lock")).unwrap();
    let packages = lock["package"].as_array().unwrap();
    if let Some(entries) = bans.get("skip") {
        for entry in entries.as_array().unwrap() {
            let spec = entry["crate"].as_str().unwrap();
            let (name, version) = spec.split_once('@').unwrap();
            assert!(packages.iter().any(|package| {
                package["name"].as_str() == Some(name)
                    && package["version"].as_str() == Some(version)
            }));
            assert!(!entry["reason"].as_str().unwrap().trim().is_empty());
        }
    }
}
