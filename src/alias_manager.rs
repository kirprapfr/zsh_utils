use crate::generate_method;

use crate::zsh_fs_tools::{
    ManagerTypes, get_zsh_path, is_valid_zsh, remove_line_zsh, write_line_zsh,
};

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;

generate_method!(
    add_alias,
    args, //arg 0 is what the alias whill be called and the rest is the command
    {
        fn single_quote(s: &str) -> String {
            format!("'{}'", s.replace('\'', "'\\''"))
        }

        // Make sure args contains an alias name and at least one command argument.
        if args.len() < 2 {
            eprintln!("Usage: <alias-name> <command> [args...]");
            return;
        }

        let zsh_command = args[1..].join(" ");

        match is_valid_zsh(&zsh_command) {
            Ok(true) => {
                let alias_line = format!("alias {}={}", args[0], single_quote(&zsh_command));

                match write_line_zsh(&ManagerTypes::Alias, alias_line.as_str()) {
                    Ok(()) => println!("Added alias {} = {}", args[0], zsh_command),
                    Err(err) => eprintln!("Failed to add alias: {err}"),
                }
            }
            Ok(false) => eprintln!("{zsh_command} is not valid zsh!"),
            Err(err) => eprintln!("Failed to validate zsh: {err}"),
        }
    }
);

generate_method!(
    remove_alias,
    args, //each arg is an alias
    {
        for arg in args.iter() {
            match remove_line_zsh(&ManagerTypes::Alias, arg) {
                Ok(()) => println!("removed {arg}"),
                Err(e) => eprintln!("failed to reomve {arg}: {e}"),
            }
        }
    }
);

#[derive(Debug, PartialEq)]
struct Alias_Struct {
    name: String,
    value: String,
}

fn parse_aliases(content: &str) -> Vec<Alias_Struct> {
    let mut aliases = Vec::new();

    for line in content.lines() {
        let Some(rest) = line.trim().strip_prefix("alias ") else {
            continue;
        };

        let Some((name, value)) = rest.split_once('=') else {
            continue;
        };

        let name = name.trim();

        let value = value.trim().trim_matches(['\'', '"']);

        aliases.push(Alias_Struct {
            name: name.to_string(),
            value: value.to_string(),
        });
    }

    aliases
}

generate_method!(list_alias, args, {
    let Ok(path) = get_zsh_path(&ManagerTypes::Alias) else {
        eprintln!("Failed to find aliases path");
        return;
    };

    let Ok(content) = std::fs::read_to_string(&path) else {
        eprintln!("Failed to read {}", path.display());
        return;
    };

    for alias in parse_aliases(&content) {
        if !args.is_empty() && !args.iter().any(|arg| arg == &alias.name) {
            continue;
        }

        println!("{} = {}", alias.name, alias.value);
    }
});
