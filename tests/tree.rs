use std::path::Path;

use repoinsight::{render, scan};

fn tree(path: &str, ignore: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sample")
        .join(path);
    let ignore: Vec<String> = ignore.iter().map(|glob| glob.to_string()).collect();
    render::tree(&scan::scan(&root, &ignore).unwrap())
}

#[test]
fn shows_a_directory() {
    let expected = "\
app.py
    Function: main()
pkg/
    broken.py (syntax error, may be incomplete)
        Function: broken()
    latin1.py (skipped: stream did not contain valid UTF-8)
    models.py
        Class: User
            Method: greet()
            Method: initial()
        Function: load_users()
";
    assert_eq!(tree("", &[]), expected);
}

#[test]
fn shows_a_single_file() {
    assert_eq!(tree("app.py", &[]), "app.py\n    Function: main()\n");
}

#[test]
fn skips_ignored_paths() {
    assert_eq!(tree("", &["pkg"]), "app.py\n    Function: main()\n");
    assert!(!tree("", &["broken.py", "latin*"]).contains("broken"));
}
