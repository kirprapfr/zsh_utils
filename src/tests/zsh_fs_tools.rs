use std::env;
use std::fs;
use std::io;

use super::common::{TempHome, lock_home};
use crate::zsh_fs_tools::{self, ManagerTypes};

#[test]
fn test_backup_zsh_rc() {
    let _lock = lock_home();
    let home = TempHome::new("backup_zsh_rc");

    let files = [
        ("init.zsh", "# init config\n"),
        ("path.zsh", "# path config\n"),
        ("alias.zsh", "# alias config\n"),
    ];
    for (name, content) in files {
        home.create_manager_file(name, content);
    }

    zsh_fs_tools::backup_zsh_rc().unwrap_or_else(|err| panic!("backup_zsh_rc failed: {err}"));

    for (name, content) in files {
        let backup_path = home.manager_file(&format!("{name}.bckp"));
        let backup = fs::read_to_string(&backup_path)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", backup_path.display()));
        assert_eq!(
            backup,
            content,
            "backup file {} did not match original {name}",
            backup_path.display()
        );
    }
}

#[test]
fn test_backup_zsh_rc_fails_when_manager_file_is_missing() {
    let _lock = lock_home();
    let home = TempHome::new("backup_missing");

    home.create_manager_file("init.zsh", "# init config\n");

    let err = zsh_fs_tools::backup_zsh_rc()
        .expect_err("backup_zsh_rc should fail when a manager file does not exist");
    assert_eq!(
        err.kind(),
        io::ErrorKind::NotFound,
        "expected NotFound error from backup_zsh_rc, got: {err}"
    );
}

#[test]
fn test_write_line_zsh_appends_to_manager_file() {
    let _lock = lock_home();
    let home = TempHome::new("write_line");

    let path_file = home.create_manager_file("path.zsh", "# existing config\n");

    zsh_fs_tools::write_line_zsh(&ManagerTypes::Path, "export FOO=bar")
        .expect("write_line_zsh should succeed");

    let content = fs::read_to_string(&path_file).unwrap();
    assert_eq!(content, "# existing config\nexport FOO=bar\n");
}

#[test]
fn test_ensure_config_files_creates_missing_files() {
    let _lock = lock_home();
    let home = TempHome::new("ensure_config_creates");

    zsh_fs_tools::ensure_config_files().expect("ensure_config_files should succeed");

    let init = fs::read_to_string(home.manager_file("init.zsh")).unwrap();
    assert!(init.contains("source ~/.config/zsh_utils/path.zsh"));
    assert!(init.contains("source ~/.config/zsh_utils/alias.zsh"));
    assert!(home.manager_file("path.zsh").exists());
    assert!(home.manager_file("alias.zsh").exists());
}

#[test]
fn test_ensure_config_files_adds_init_source_to_zshrc() {
    let _lock = lock_home();
    let home = TempHome::new("ensure_config_zshrc");

    let zshrc = home.path().join(".zshrc");
    fs::write(&zshrc, "export EDITOR=nvim").unwrap();

    zsh_fs_tools::ensure_config_files().expect("ensure_config_files should succeed");

    let content = fs::read_to_string(&zshrc).unwrap();
    assert_eq!(
        content,
        "export EDITOR=nvim\nsource ~/.config/zsh_utils/init.zsh\n"
    );
}

#[test]
fn test_ensure_config_files_does_not_duplicate_zshrc_source() {
    let _lock = lock_home();
    let home = TempHome::new("ensure_config_zshrc_no_dup");

    let zshrc = home.path().join(".zshrc");
    let original = "source ~/.config/zsh_utils/init.zsh\n";
    fs::write(&zshrc, original).unwrap();

    zsh_fs_tools::ensure_config_files().expect("ensure_config_files should succeed");

    let content = fs::read_to_string(&zshrc).unwrap();
    assert_eq!(content, original);
}

#[test]
fn test_ensure_config_files_preserves_existing_files() {
    let _lock = lock_home();
    let home = TempHome::new("ensure_config_preserves");

    for (name, content) in [
        ("init.zsh", "# custom init\n"),
        ("path.zsh", "export PATH=\"/custom\":$PATH\n"),
        ("alias.zsh", "alias ll='ls -la'\n"),
    ] {
        home.create_manager_file(name, content);
    }

    zsh_fs_tools::ensure_config_files().expect("ensure_config_files should succeed");

    for (name, content) in [
        ("init.zsh", "# custom init\n"),
        ("path.zsh", "export PATH=\"/custom\":$PATH\n"),
        ("alias.zsh", "alias ll='ls -la'\n"),
    ] {
        let actual = fs::read_to_string(home.manager_file(name)).unwrap();
        assert_eq!(actual, content, "{name} should not be overwritten");
    }
}

#[test]
fn test_write_line_zsh_fails_when_home_is_unset() {
    let _lock = lock_home();
    let _home = TempHome::new("home_unset");
    // SAFETY: HOME_LOCK ensures no other test is reading or writing HOME.
    unsafe { env::remove_var("HOME") };

    let err = zsh_fs_tools::write_line_zsh(&ManagerTypes::Path, "export PATH=\"/tmp\"")
        .expect_err("write_line_zsh should fail when HOME is unset");
    assert_eq!(
        err.kind(),
        io::ErrorKind::NotFound,
        "expected NotFound error when HOME is unset, got: {err}"
    );
    assert!(
        err.to_string().contains("HOME is not set"),
        "expected error message to mention HOME, got: {err}"
    );
}
