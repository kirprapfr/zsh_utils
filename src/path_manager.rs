use std::path;

use crate::generate_method;
use crate::zsh_fs_tools::{self, remove_line_zsh, write_line_zsh};

generate_method!(add_to_path, paths, {
    for path in paths {
        match std::path::Path::new(&path).try_exists() {
            Ok(true) => match write_line_zsh(
                &zsh_fs_tools::ManagerTypes::Path,
                &format!("export PATH=\"{path}\":$PATH "),
            ) {
                Ok(()) => println!("added {path} to path"),
                Err(err) => eprintln!("Could not update .zshrc: {err}"),
            },
            Ok(false) => println!("{path} does not exist."),
            Err(err) => eprintln!("Could not check {path}: {err}"),
        }
    }
});
generate_method!(remove_from_path, paths, {
    for path in paths {
        match remove_line_zsh(
            &zsh_fs_tools::ManagerTypes::Path,
            &format!("export PATH=\"{path}\":$PATH"),
        ) {
            Ok(()) => println!("removed {path} from path"),
            Err(err) => eprintln!("Could not update .zshrc: {err}"),
        }
    }
});
