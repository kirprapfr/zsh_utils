use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

// Tests mutate the process-wide HOME variable, so they must run one at a time.
static HOME_LOCK: Mutex<()> = Mutex::new(());

pub struct TempHome {
    dir: PathBuf,
    original_home: Option<OsString>,
}

impl TempHome {
    pub fn new(test_name: &str) -> Self {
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

    pub fn path(&self) -> &PathBuf {
        &self.dir
    }

    pub fn manager_file(&self, name: &str) -> PathBuf {
        self.dir.join(".config/zsh_utils").join(name)
    }

    pub fn create_manager_file(&self, name: &str, content: &str) -> PathBuf {
        let path = self.manager_file(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|err| {
                panic!(
                    "failed to create manager directory {}: {err}",
                    parent.display()
                )
            });
        }
        fs::write(&path, content)
            .unwrap_or_else(|err| panic!("failed to write {}: {err}", path.display()));
        path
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

pub fn lock_home() -> std::sync::MutexGuard<'static, ()> {
    // Recover from a poisoned lock so a failing test doesn't mask the real error.
    HOME_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
