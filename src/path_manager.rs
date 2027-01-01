use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::generate_method;
use crate::zsh_fs_tools::{ManagerTypes, get_zsh_path, write_line_zsh};

/// Expands a leading `~`, makes the path absolute and removes redundant
/// separators, `.` and `..` components. Symlinks are left untouched so that
/// removing a path works even after the directory no longer exists.
fn normalize_path(input: &str) -> String {
    let expanded = if input == "~" {
        std::env::var("HOME").unwrap_or_else(|_| input.to_string())
    } else if let Some(rest) = input.strip_prefix("~/") {
        match std::env::var("HOME") {
            Ok(home) => format!("{home}/{rest}"),
            Err(_) => input.to_string(),
        }
    } else {
        input.to_string()
    };

    let path = Path::new(&expanded);
    let absolute = if path.is_absolute() {
        PathBuf::from(path)
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(path),
            Err(_) => PathBuf::from(path),
        }
    };

    let mut normalized = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }

    normalized.to_string_lossy().into_owned()
}

/// Returns the path stored in a `export PATH="<path>":$PATH` line.
fn path_from_export_line(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("export PATH=")?;
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &rest[1..];
    let end = rest.find(quote)?;
    let value = &rest[..end];
    let after = rest[end + 1..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    if !after.starts_with("$PATH") {
        return None;
    }
    Some(normalize_path(value))
}

fn read_path_file() -> io::Result<String> {
    let path = get_zsh_path(&ManagerTypes::Path)?;
    match fs::read_to_string(&path) {
        Ok(content) => Ok(content),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(err),
    }
}

fn path_entry_exists(normalized: &str) -> io::Result<bool> {
    let content = read_path_file()?;
    Ok(content
        .lines()
        .filter_map(path_from_export_line)
        .any(|existing| existing == normalized))
}

/// Removes every entry matching `normalized` from path.zsh. Returns whether at
/// least one line was removed.
fn remove_path_entry(normalized: &str) -> io::Result<bool> {
    let path = get_zsh_path(&ManagerTypes::Path)?;
    let content = read_path_file()?;

    let mut removed = false;
    let filtered: Vec<&str> = content
        .lines()
        .filter(|line| {
            let matches = path_from_export_line(line).as_deref() == Some(normalized);
            if matches {
                removed = true;
            }
            !matches
        })
        .collect();

    if removed {
        let mut new_content = filtered.join("\n");
        if !new_content.is_empty() {
            new_content.push('\n');
        }
        fs::write(path, new_content)?;
    }

    Ok(removed)
}

generate_method!(add_to_path, paths, {
    for path in paths {
        let normalized = normalize_path(&path);
        match Path::new(&normalized).try_exists() {
            Ok(true) => match path_entry_exists(&normalized) {
                Ok(true) => println!("{normalized} is already in path"),
                Ok(false) => {
                    let line = format!("export PATH=\"{normalized}\":$PATH");
                    match write_line_zsh(&ManagerTypes::Path, &line) {
                        Ok(()) => println!("added {normalized} to path"),
                        Err(err) => eprintln!("Could not add {normalized}: {err}"),
                    }
                }
                Err(err) => eprintln!("Could not check {normalized}: {err}"),
            },
            Ok(false) => println!("{path} does not exist."),
            Err(err) => eprintln!("Could not check {path}: {err}"),
        }
    }
});

generate_method!(remove_from_path, paths, {
    for path in paths {
        let normalized = normalize_path(&path);
        match remove_path_entry(&normalized) {
            Ok(true) => println!("removed {normalized} from path"),
            Ok(false) => eprintln!("{normalized} is not in path"),
            Err(err) => eprintln!("Could not remove {normalized}: {err}"),
        }
    }
});
