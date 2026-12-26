#[test]
fn website_checks_install_the_pinned_offline_workflow_linter() {
    let pin: toml::Value = toml::from_str(include_str!("../../mise.toml")).unwrap();
    let version = pin["tools"]["github:jdx/arbitre"].as_str().unwrap();
    let components: Vec<_> = version.split('.').collect();
    assert_eq!(components.len(), 3);
    assert!(components.iter().all(|part| part.parse::<u32>().is_ok()));

    let recipe = include_str!("../../justfile")
        .split_once("\nlint-workflows:\n")
        .unwrap()
        .1
        .split_once("\n\n")
        .unwrap()
        .0;
    assert!(
        recipe
            .lines()
            .any(|line| line.trim() == "arbitre --no-online")
    );

    let checks =
        yaml_rust2::YamlLoader::load_from_str(include_str!("../../.github/workflows/checks.yml"))
            .unwrap();
    let steps = checks[0]["jobs"]["website"]["steps"].as_vec().unwrap();
    assert!(steps.iter().any(|step| {
        step["with"]["install_args"].as_str().is_some_and(|args| {
            args.split_whitespace()
                .any(|arg| arg == "github:jdx/arbitre")
        })
    }));
}
