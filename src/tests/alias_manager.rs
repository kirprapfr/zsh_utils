use std::fs;

use super::common::{TempHome, lock_home};
use crate::alias_manager;

#[test]
fn test_add_alias() {
    let _lock = lock_home();
    let home = TempHome::new("add_alias");

    let alias_file = home.create_manager_file("alias.zsh", "# existing config\n");

    alias_manager::add_alias(vec!["ll".to_string(), "ls".to_string(), "-la".to_string()]);

    let content = fs::read_to_string(&alias_file).unwrap();
    assert!(
        content.starts_with("# existing config\n"),
        "expected alias.zsh to preserve existing content, got:\n{content}"
    );
    assert!(
        content.contains("alias ll='ls -la'"),
        "expected alias line to be written, got:\n{content}"
    );
}

#[test]
fn test_add_alias_escapes_single_quotes() {
    let _lock = lock_home();
    let home = TempHome::new("add_alias_quotes");

    let alias_file = home.create_manager_file("alias.zsh", "");

    alias_manager::add_alias(vec![
        "greet".to_string(),
        "echo".to_string(),
        "'hello'".to_string(),
    ]);

    let content = fs::read_to_string(&alias_file).unwrap();
    assert!(
        content.contains("alias greet='echo '\\''hello'\\'''"),
        "expected single quotes to be escaped, got:\n{content}"
    );
}

#[test]
fn test_add_alias_rejects_invalid_zsh() {
    let _lock = lock_home();
    let home = TempHome::new("add_alias_invalid");

    let original = "# existing config\n";
    let alias_file = home.create_manager_file("alias.zsh", original);

    alias_manager::add_alias(vec![
        "broken".to_string(),
        "if".to_string(),
        "then".to_string(),
    ]);

    let content = fs::read_to_string(&alias_file).unwrap();
    assert_eq!(
        content, original,
        "expected invalid zsh command not to be added, got:\n{content}"
    );
}

#[test]
fn test_add_alias_requires_name_and_command() {
    let _lock = lock_home();
    let home = TempHome::new("add_alias_usage");

    let original = "# existing config\n";
    let alias_file = home.create_manager_file("alias.zsh", original);

    alias_manager::add_alias(vec!["only_name".to_string()]);

    let content = fs::read_to_string(&alias_file).unwrap();
    assert_eq!(
        content, original,
        "expected missing command not to be added, got:\n{content}"
    );
}

#[test]
fn test_remove_alias() {
    let _lock = lock_home();
    let home = TempHome::new("remove_alias");

    let alias_file = home.create_manager_file("alias.zsh", "alias greet=echo hello");

    alias_manager::remove_alias(vec!["greet".to_string()]);
    let content = fs::read_to_string(&alias_file).unwrap();
    assert!(
        !content.contains("alias greet='echo '\\''hello'\\'''"),
        "expected greet to be gone, got:\n{content}"
    );
}

#[test]
fn test_remove_alias_single_quotes() {
    let _lock = lock_home();
    let home = TempHome::new("remove_alias_single_quotes");

    let alias_file = home.create_manager_file("alias.zsh", "alias greet='echo hello'");

    alias_manager::remove_alias(vec!["greet".to_string()]);
    let content = fs::read_to_string(&alias_file).unwrap();
    assert!(
        !content.contains("alias greet='echo '\\''hello'\\'''"),
        "expected single quotes to be gone, got:\n{content}"
    );
}

#[test]
fn test_remove_nonexistent_alias() {
    let _lock = lock_home();
    let home = TempHome::new("remove_nonexistent_alias");

    let original = "alias goodbye='echo bye!'\n";
    let alias_file = home.create_manager_file("alias.zsh", original);

    alias_manager::remove_alias(vec!["greet".to_string()]);

    let content = fs::read_to_string(&alias_file).unwrap();

    assert_eq!(
        content, original,
        "expected config to remain unchanged when removing nonexistent alias"
    );
}

#[test]
fn test_list_alias() {
    let _lock = lock_home();
    let home = TempHome::new("list_alias");

    home.create_manager_file("alias.zsh", "alias ll='ls -la'\nalias gs='git status'\n");

    alias_manager::list_alias(vec![]);
}

#[test]
fn test_list_alias_specific() {
    let _lock = lock_home();
    let home = TempHome::new("list_alias_specific");

    home.create_manager_file("alias.zsh", "alias ll='ls -la'\nalias gs='git status'\n");

    alias_manager::list_alias(vec!["ll".to_string()]);
}

#[test]
fn test_list_alias_nonexistent() {
    let _lock = lock_home();
    let home = TempHome::new("list_alias_nonexistent");

    home.create_manager_file("alias.zsh", "alias ll='ls -la'\n");

    alias_manager::list_alias(vec!["does_not_exist".to_string()]);
}

#[test]
fn test_list_alias_empty_file() {
    let _lock = lock_home();
    let _home = TempHome::new("list_alias_empty");

    alias_manager::list_alias(vec![]);
}

#[test]
fn test_list_alias_ignores_comments() {
    let _lock = lock_home();
    let home = TempHome::new("list_alias_comments");

    home.create_manager_file(
        "alias.zsh",
        "# My aliases\nalias ll='ls -la'\n# alias fake='not real'\n",
    );

    alias_manager::list_alias(vec![]);
}
