use crate::generate_method;
use crate::zsh_fs_tools;
use crate::zsh_fs_tools::ManagerTypes;
use crate::zsh_fs_tools::remove_line_zsh;
use crate::zsh_fs_tools::write_line_zsh;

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

        match zsh_fs_tools::is_valid_zsh(&zsh_command) {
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
