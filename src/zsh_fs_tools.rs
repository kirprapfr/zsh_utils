use std::env;
use std::fs::{OpenOptions, read_to_string, write};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(EnumIter)]
pub enum ManagerTypes {
    Init,
    Path,
    Alias,
}

fn initial_content(manager: &ManagerTypes) -> &'static str {
    match manager {
        ManagerTypes::Init => {
            "source ~/.config/zsh_utils/path.zsh\nsource ~/.config/zsh_utils/alias.zsh\n"
        }
        ManagerTypes::Path | ManagerTypes::Alias => "",
    }
}

const INIT_SOURCE_LINE: &str = "source ~/.config/zsh_utils/init.zsh";

/// Creates the config directory and any missing manager files, and makes sure
/// ~/.zshrc sources init.zsh. Existing files are left untouched apart from
/// appending the source line to ~/.zshrc when it is missing.
pub fn ensure_config_files() -> io::Result<()> {
    let dir = get_zsh_path(&ManagerTypes::Init)?
        .parent()
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Invalid config path"))?;
    std::fs::create_dir_all(&dir)?;

    for manager in ManagerTypes::iter() {
        let path = get_zsh_path(&manager)?;
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => file.write_all(initial_content(&manager).as_bytes())?,
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }

    ensure_zshrc_sources_init()?;
    Ok(())
}

fn ensure_zshrc_sources_init() -> io::Result<()> {
    let home = env::var_os("HOME")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
    let zshrc = PathBuf::from(home).join(".zshrc");

    let content = match read_to_string(&zshrc) {
        Ok(content) => content,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };

    if content.lines().any(|line| line.trim() == INIT_SOURCE_LINE) {
        return Ok(());
    }

    let mut file = OpenOptions::new().append(true).create(true).open(&zshrc)?;
    if !content.is_empty() && !content.ends_with('\n') {
        writeln!(file)?;
    }
    writeln!(file, "{INIT_SOURCE_LINE}")?;
    Ok(())
}

pub fn get_zsh_path(manager: &ManagerTypes) -> io::Result<PathBuf> {
    #![allow(unused)] //prevents warning for manager not being listed
    let manager_file = match manager {
        ManagerTypes::Init => "init.zsh",
        ManagerTypes::Path => "path.zsh",
        ManagerTypes::Alias => "alias.zsh",
        _ => {
            eprintln!("ManagerType Not Found. See Trace back");
            ""
        }
    };

    let home = env::var_os("HOME")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;

    Ok(PathBuf::from(home).join(format!(".config/zsh_utils/{manager_file}")))
}

pub fn write_line_zsh(manager: &ManagerTypes, line: &str) -> io::Result<()> {
    let path = get_zsh_path(manager)?;
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;

    writeln!(file, "{line}")?;
    Ok(())
}

pub fn remove_line_zsh(manager: &ManagerTypes, parameter: &str) -> io::Result<()> {
    let path = get_zsh_path(manager)?;
    let content = read_to_string(&path)?;

    let filtered: Vec<&str> = content
        .lines()
        .filter(|line| !line.contains(parameter))
        .collect();
    write(path, filtered.join("\n") + "\n")?;
    Ok(())
}

pub fn backup_zsh_rc() -> std::io::Result<()> {
    for manager_type in ManagerTypes::iter() {
        let path = get_zsh_path(&manager_type)?;
        let mut backup_path = path.as_os_str().to_os_string();
        backup_path.push(".bckp");
        let backup_path = std::path::PathBuf::from(backup_path);

        let bytes = std::fs::copy(&path, &backup_path)?;
        println!("Copied {bytes} bytes to {}", backup_path.display());
    }
    Ok(())
}

pub fn is_valid_zsh(input: &str) -> std::io::Result<bool> {
    let status = Command::new("zsh").args(["-n", "-c", input]).status()?;

    Ok(status.success())
}
