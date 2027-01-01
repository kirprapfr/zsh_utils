mod alias_manager;
pub mod method_factory;
mod path_manager;
#[cfg(test)]
mod tests;
pub mod zsh_fs_tools;

fn print_help() {
    println!(
        "\
{name} {version}

Usage:
  {name} <command> [arguments...]

Commands:
  add_path <path>...       Add existing directories to PATH in path.zsh
  remove_path <path>...    Remove directories from PATH in path.zsh
  add_alias <name> <cmd>   Add an alias to alias.zsh
  remove_alias <name>...   Remove aliases from alias.zsh
  list_alias [name]...     List aliases
  backup                   Back up config files
  help                     Show this help message
  version                  Show version information",
        name = env!("CARGO_PKG_NAME"),
        version = env!("CARGO_PKG_VERSION"),
    );
}

fn main() {
    if let Err(err) = zsh_fs_tools::ensure_config_files() {
        eprintln!("Failed to ensure config files: {err}");
        std::process::exit(1);
    }

    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <command> [arguments...]", args[0]);
        eprintln!("Run '{} help' for more information.", args[0]);
        return;
    }

    let sub_args = args[2..].to_vec();

    match &args[1][..] {
        "add_path" => path_manager::add_to_path(sub_args),
        "remove_path" => path_manager::remove_from_path(sub_args),
        "add_alias" => alias_manager::add_alias(sub_args),
        "remove_alias" => alias_manager::remove_alias(sub_args),
        "list_alias" => alias_manager::list_alias(sub_args),
        "backup" => zsh_fs_tools::backup_zsh_rc()
            .unwrap_or_else(|err| panic!("backup_zsh_rc failed: {err}")),
        "help" | "--help" | "-h" => print_help(),
        "version" | "--version" | "-V" => println!(
            "{} {}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        ),
        _ => eprintln!("Unknown command: {}", args[1]),
    }
}
