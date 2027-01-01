use std::collections::HashMap;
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
    for ManagerType in ManagerTypes::iter() {
        let path = get_zsh_path(&ManagerType)?;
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
