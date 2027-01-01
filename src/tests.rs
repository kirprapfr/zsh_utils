use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use super::*;

// Tests mutate the process-wide HOME variable, so they must run one at a time.
static HOME_LOCK: Mutex<()> = Mutex::new(());

struct TempHome {
    dir: PathBuf,
    original_home: Option<OsString>,
}

impl TempHome {
    fn new(test_name: &str) -> Self {
        let dir = env::temp_dir().join(format!(
            "zsh_path_manager_{test_name}_{}",
            std::process::id()
        ));
        if let Err(err) = fs::remove_dir_all(&dir)
            && err.kind() != io::ErrorKind::NotFound
        {
            panic!("failed to clean up old temp home {}: {err}", dir.display());
        }
        fs::create_dir_all(&dir)
            .unwrap_or_else(|err| panic!("failed to create temp home {}: {err}", dir.display()));

        let original_home = env::var_os("HOME");
        // SAFETY: HOME_LOCK ensures no other test is reading or writing HOME.
        unsafe { env::set_var("HOME", &dir) };

        Self { dir, original_home }
    }

    fn path(&self) -> &PathBuf {
        &self.dir
    }
}

impl Drop for TempHome {
    fn drop(&mut self) {
        match &self.original_home {
            // SAFETY: HOME_LOCK is still held until the test returns.
            Some(home) => unsafe { env::set_var("HOME", home) },
            None => unsafe { env::remove_var("HOME") },
        }
        if let Err(err) = fs::remove_dir_all(&self.dir) {
            eprintln!(
                "warning: failed to remove temp home {}: {err}",
                self.dir.display()
            );
        }
    }
}

fn lock_home() -> std::sync::MutexGuard<'static, ()> {
    // Recover from a poisoned lock so a failing test doesn't mask the real error.
    HOME_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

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

    let zshrc = home.path().join(".zshrc");
    fs::write(&zshrc, "# existing config\n")
        .unwrap_or_else(|err| panic!("failed to write {}: {err}", zshrc.display()));

    let test_paths: Vec<String> = test_dirs
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();

    zsh_fs_tools::backup_zsh_rc().unwrap_or_else(|err| panic!("backup_zsh_rc failed: {err}"));
    path_manager::add_to_path(test_paths);

    let content = fs::read_to_string(&zshrc)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", zshrc.display()));
    assert!(
        content.starts_with("# existing config\n"),
        "expected .zshrc to preserve existing content, got:\n{content}"
    );
    for dir in &test_dirs {
        let path = dir.to_string_lossy();
        let expected = format!("export PATH=\"{path}\"");
        assert!(
            content.contains(&expected),
            "expected .zshrc to contain {expected:?}, got:\n{content}"
        );
    }

    let backup_path = home.path().join(".zshrc.bckp");
    let backup = fs::read_to_string(&backup_path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", backup_path.display()));
    assert_eq!(
        backup,
        "# existing config\n",
        "backup file {} did not match original .zshrc",
        backup_path.display()
    );
}

#[test]
fn test_add_to_path_skips_nonexistent_directory() {
    let _lock = lock_home();
    let home = TempHome::new("skip_nonexistent");

    let zshrc = home.path().join(".zshrc");
    fs::write(&zshrc, "# existing config\n")
        .unwrap_or_else(|err| panic!("failed to write {}: {err}", zshrc.display()));

    let missing = home.path().join("does_not_exist");
    path_manager::add_to_path(vec![missing.to_string_lossy().into_owned()]);

    let content = fs::read_to_string(&zshrc)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", zshrc.display()));
    assert_eq!(
        content,
        "# existing config\n",
        "expected nonexistent path {} not to be added to .zshrc, got:\n{content}",
        missing.display()
    );
}

#[test]
fn test_backup_zsh_rc_fails_when_zshrc_is_missing() {
    let _lock = lock_home();
    let _home = TempHome::new("backup_missing");

    let err = zsh_fs_tools::backup_zsh_rc()
        .expect_err("backup_zsh_rc should fail when .zshrc does not exist");
    assert_eq!(
        err.kind(),
        io::ErrorKind::NotFound,
        "expected NotFound error from backup_zsh_rc, got: {err}"
    );
}

#[test]
fn test_write_line_zsh_fails_when_home_is_unset() {
    let _lock = lock_home();
    let _home = TempHome::new("home_unset");
    // SAFETY: HOME_LOCK ensures no other test is reading or writing HOME.
    unsafe { env::remove_var("HOME") };

    let err =
        zsh_fs_tools::write_line_zsh(&zsh_fs_tools::ManagerTypes::Path, "export PATH=\"/tmp\"")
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

#[test]
fn test_remove_from_path() {
    let _lock = lock_home();
    let home = TempHome::new("remove_from_path");

    let test_dir = home.path().join("test_dir");
    fs::create_dir_all(&test_dir).unwrap();

    let path = test_dir.to_string_lossy().into_owned();
    let zshrc = home.path().join(".zshrc");

    let existing_content =
        format!("# existing config\nexport PATH=\"{path}\":$PATH\nexport EDITOR=nvim\n");

    fs::write(&zshrc, &existing_content).unwrap();

    path_manager::remove_from_path(vec![path.clone()]);

    let content = fs::read_to_string(&zshrc).unwrap();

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

    let zshrc = home.path().join(".zshrc");

    let content = format!(
        "export PATH=\"{}\":$PATH\nexport PATH=\"{}\":$PATH\nexport EDITOR=nvim\n",
        paths[0], paths[1]
    );

    fs::write(&zshrc, content).unwrap();

    path_manager::remove_from_path(paths.clone());

    let result = fs::read_to_string(&zshrc).unwrap();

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

    let zshrc = home.path().join(".zshrc");

    fs::write(
        &zshrc,
        format!("export PATH=\"{path}\":$PATH\nexport EDITOR=nvim\n"),
    )
    .unwrap();

    path_manager::remove_from_path(vec![path.clone()]);

    let content = fs::read_to_string(&zshrc).unwrap();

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

    let zshrc = home.path().join(".zshrc");
    let original = "# existing config\nexport EDITOR=nvim\n";

    fs::write(&zshrc, original).unwrap();

    path_manager::remove_from_path(vec![]);

    let content = fs::read_to_string(&zshrc).unwrap();

    assert_eq!(content, original);
}
