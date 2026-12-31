use std::env;
use std::fs::{OpenOptions, read_to_string, write};
use std::io::{self, Write};
use std::path::PathBuf;

fn get_zsh_path() -> io::Result<PathBuf> {
    let home = env::var_os("HOME")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;

    Ok(PathBuf::from(home).join(".zshrc"))
}

pub fn write_line_zsh(line: &str) -> io::Result<()> {
    let path = get_zsh_path()?;
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;

    writeln!(file, "{line}")?;
    Ok(())
}

pub fn remove_line_zsh(parameter: &str) -> io::Result<()> {
    let path = get_zsh_path()?;
    let content = read_to_string(&path)?;

    let filtered: Vec<&str> = content
        .lines()
        .filter(|line| !line.contains(parameter))
        .collect();

    write(path, filtered.join("\n") + "\n")?;

    Ok(())
}

pub fn backup_zsh_rc() -> std::io::Result<()> {
    let path = get_zsh_path()?;
    let mut backup_path = path.as_os_str().to_os_string();
    backup_path.push(".bckp");
    let backup_path = std::path::PathBuf::from(backup_path);

    let bytes = std::fs::copy(&path, &backup_path)?;
    println!("Copied {bytes} bytes to {}", backup_path.display());

    Ok(())
}
