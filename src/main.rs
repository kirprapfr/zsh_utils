mod alias_manager;
pub mod method_factory;
mod path_manager;
#[cfg(test)]
mod tests;
pub mod zsh_fs_tools;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: <program> add_path [arguments...]");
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
        _ => eprintln!("Unknown command: {}", args[1]),
    }
}
