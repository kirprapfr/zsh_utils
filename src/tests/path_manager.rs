use std::fs;

use super::common::{TempHome, lock_home};
use crate::path_manager;

#[test]
fn test_add_to_path() {
    let _lock = lock_home();
    let home = TempHome::new("add_to_path");

    let test_dirs = [
        home.path().join("test_dir_1"),
        home.path().join("test_dir_2"),
    ];
    for dir in &test_dirs {
        fs::create_dir_all(dir).unwrap_or_else(|err| {
            panic!("failed to create test directory {}: {err}", dir.display())
        });
    }

    let path_file = home.create_manager_file("path.zsh", "# existing config\n");

    let test_paths: Vec<String> = test_dirs
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();

    path_manager::add_to_path(test_paths);

    let content = fs::read_to_string(&path_file)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path_file.display()));
    assert!(
        content.starts_with("# existing config\n"),
        "expected path.zsh to preserve existing content, got:\n{content}"
    );
    for dir in &test_dirs {
        let path = dir.to_string_lossy();
        let expected = format!("export PATH=\"{path}\":$PATH");
        assert!(
            content.contains(&expected),
            "expected path.zsh to contain {expected:?}, got:\n{content}"
        );
    }
}

#[test]
fn test_add_to_path_normalizes_trailing_slash_and_dedupes() {
    let _lock = lock_home();
    let home = TempHome::new("add_to_path_normalize");

    let dir = home.path().join("test_dir");
    fs::create_dir_all(&dir).unwrap();
    let base = dir.to_string_lossy().into_owned();
    let with_slash = format!("{base}/");

    let path_file = home.create_manager_file("path.zsh", "");

    path_manager::add_to_path(vec![with_slash.clone(), with_slash, base.clone()]);

    let content = fs::read_to_string(&path_file).unwrap();
    let expected = format!("export PATH=\"{base}\":$PATH");
    let count = content.lines().filter(|line| line.contains(&base)).count();
    assert_eq!(count, 1, "expected exactly one PATH entry, got:\n{content}");
    assert!(
        content.contains(&expected),
        "expected normalized entry {expected:?}, got:\n{content}"
    );
    assert!(
        !content.contains(&format!("{base}/")),
        "expected no trailing slash in entry, got:\n{content}"
    );
}

#[test]
fn test_remove_from_path_matches_trailing_slash_entry() {
    let _lock = lock_home();
    let home = TempHome::new("remove_trailing_slash");

    let path_file = home.create_manager_file(
        "path.zsh",
        "export PATH=\"/home/kirpr/.cargo/bin/\":$PATH \nexport EDITOR=nvim\n",
    );

    path_manager::remove_from_path(vec!["/home/kirpr/.cargo/bin".to_string()]);

    let content = fs::read_to_string(&path_file).unwrap();
    assert!(
        !content.contains(".cargo/bin"),
        "expected trailing-slash entry to be removed, got:\n{content}"
    );
    assert!(content.contains("export EDITOR=nvim"));
}

#[test]
fn test_add_to_path_skips_nonexistent_directory() {
    let _lock = lock_home();
    let home = TempHome::new("skip_nonexistent");

    let path_file = home.create_manager_file("path.zsh", "# existing config\n");

    let missing = home.path().join("does_not_exist");
    path_manager::add_to_path(vec![missing.to_string_lossy().into_owned()]);

    let content = fs::read_to_string(&path_file)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path_file.display()));
    assert_eq!(
        content,
        "# existing config\n",
        "expected nonexistent path {} not to be added to path.zsh, got:\n{content}",
        missing.display()
    );
}

#[test]
fn test_remove_from_path() {
    let _lock = lock_home();
    let home = TempHome::new("remove_from_path");

    let test_dir = home.path().join("test_dir");
    fs::create_dir_all(&test_dir).unwrap();

    let path = test_dir.to_string_lossy().into_owned();

    let existing_content =
        format!("# existing config\nexport PATH=\"{path}\":$PATH\nexport EDITOR=nvim\n");
    let path_file = home.create_manager_file("path.zsh", &existing_content);

    path_manager::remove_from_path(vec![path.clone()]);

    let content = fs::read_to_string(&path_file).unwrap();

    assert!(
        !content.contains(&path),
        "expected PATH entry to be removed, got:\n{content}"
    );

    assert!(
        content.contains("# existing config"),
        "expected existing configuration to be preserved"
    );

    assert!(
        content.contains("export EDITOR=nvim"),
        "expected unrelated configuration to be preserved"
    );
}

#[test]
fn test_remove_multiple_paths() {
    let _lock = lock_home();
    let home = TempHome::new("remove_multiple_paths");

    let dirs = [home.path().join("dir_1"), home.path().join("dir_2")];

    for dir in &dirs {
        fs::create_dir_all(dir).unwrap();
    }

    let paths: Vec<String> = dirs
        .iter()
        .map(|dir| dir.to_string_lossy().into_owned())
        .collect();

    let content = format!(
        "export PATH=\"{}\":$PATH\nexport PATH=\"{}\":$PATH\nexport EDITOR=nvim\n",
        paths[0], paths[1]
    );
    let path_file = home.create_manager_file("path.zsh", &content);

    path_manager::remove_from_path(paths.clone());

    let result = fs::read_to_string(&path_file).unwrap();

    for path in &paths {
        assert!(
            !result.contains(path),
            "expected {path} to be removed, got:\n{result}"
        );
    }

    assert!(
        result.contains("export EDITOR=nvim"),
        "expected unrelated configuration to remain"
    );
}

#[test]
fn test_remove_nonexistent_path() {
    let _lock = lock_home();
    let home = TempHome::new("remove_nonexistent");

    let missing = home.path().join("deleted_directory");
    let path = missing.to_string_lossy().into_owned();

    let path_file = home.create_manager_file(
        "path.zsh",
        &format!("export PATH=\"{path}\":$PATH\nexport EDITOR=nvim\n"),
    );

    path_manager::remove_from_path(vec![path.clone()]);

    let content = fs::read_to_string(&path_file).unwrap();

    assert!(
        !content.contains(&path),
        "expected nonexistent PATH entry to be removed, got:\n{content}"
    );

    assert!(content.contains("export EDITOR=nvim"));
}

#[test]
fn test_remove_from_path_empty_input() {
    let _lock = lock_home();
    let home = TempHome::new("remove_empty");

    let original = "# existing config\nexport EDITOR=nvim\n";
    let path_file = home.create_manager_file("path.zsh", original);

    path_manager::remove_from_path(vec![]);

    let content = fs::read_to_string(&path_file).unwrap();

    assert_eq!(content, original);
}

#[test]
fn test_remove_from_path_trailing_slash_and_duplicates() {
    let _lock = lock_home();
    let home = TempHome::new("remove_trailing_slash");

    let test_dir = home.path().join("test_dir");
    fs::create_dir_all(&test_dir).unwrap();

    let path = test_dir.to_string_lossy().into_owned();
    let existing_content = format!(
        "# existing config\nexport PATH=\"{path}/\":$PATH \nexport PATH=\"{path}/\":$PATH \nexport EDITOR=nvim\n"
    );
    let path_file = home.create_manager_file("path.zsh", &existing_content);

    path_manager::remove_from_path(vec![path.clone()]);

    let content = fs::read_to_string(&path_file).unwrap();
    assert!(
        !content.contains(&path),
        "expected all duplicate entries to be removed, got:\n{content}"
    );
    assert!(content.contains("export EDITOR=nvim"));
}

#[test]
fn test_add_to_path_normalizes_and_deduplicates() {
    let _lock = lock_home();
    let home = TempHome::new("add_dedup");

    let test_dir = home.path().join("test_dir");
    fs::create_dir_all(&test_dir).unwrap();

    let path = test_dir.to_string_lossy().into_owned();
    let path_file = home.create_manager_file("path.zsh", "");

    path_manager::add_to_path(vec![format!("{path}/")]);
    path_manager::add_to_path(vec![path.clone()]);

    let content = fs::read_to_string(&path_file).unwrap();
    let expected = format!("export PATH=\"{path}\":$PATH");
    let count = content.lines().filter(|line| *line == expected).count();
    assert_eq!(count, 1, "expected exactly one entry, got:\n{content}");
}

#[test]
fn test_remove_from_path_does_not_remove_prefix_match() {
    let _lock = lock_home();
    let home = TempHome::new("remove_prefix");

    let short = home.path().join("foo");
    let long = home.path().join("foobar");
    fs::create_dir_all(&short).unwrap();
    fs::create_dir_all(&long).unwrap();

    let short_path = short.to_string_lossy().into_owned();
    let long_path = long.to_string_lossy().into_owned();
    let existing_content = format!(
        "export PATH=\"{short_path}\":$PATH\nexport PATH=\"{long_path}\":$PATH\n"
    );
    let path_file = home.create_manager_file("path.zsh", &existing_content);

    path_manager::remove_from_path(vec![short_path.clone()]);

    let content = fs::read_to_string(&path_file).unwrap();
    assert!(!content.contains(&format!("export PATH=\"{short_path}\":$PATH")));
    assert!(content.contains(&long_path), "got:\n{content}");
}

#[test]
fn test_remove_from_path_missing_leaves_file_untouched() {
    let _lock = lock_home();
    let home = TempHome::new("remove_missing_untouched");

    let existing_content = "# existing config\nexport PATH=\"/tmp/somewhere\":$PATH\n";
    let path_file = home.create_manager_file("path.zsh", existing_content);

    path_manager::remove_from_path(vec!["/tmp/not_there".to_string()]);

    let content = fs::read_to_string(&path_file).unwrap();
    assert_eq!(content, existing_content);
}
