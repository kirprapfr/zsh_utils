mod add_path;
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
        "add_path" => add_path::add_to_path(sub_args),
        _ => eprintln!("Unknown command: {}", args[1]),
    }
}
