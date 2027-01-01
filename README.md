# ZSH UTILS
 zsh_utils is a way to simplify managing zsh. you can do things such as add path, remove from path, and manage aliases. (see below for commands)
 ---
 ## Installation
 install from crates.io (reccomended):
 ```
 cargo install zsh_utils
 ```
 or [build from source](building-from-source)
 ---
## Commands

zsh_utils is very young, and is meant to be simple, so commands should hopefully be easy.

```
zsh_path_manager 1.0.0

Usage:
  zsh_path_manager <command> [arguments...]

Commands:
  add_path <path>...       Add existing directories to PATH in path.zsh
  remove_path <path>...    Remove directories from PATH in path.zsh
  add_alias <name> <cmd>   Add an alias to alias.zsh
  remove_alias <name>...   Remove aliases from alias.zsh
  list_alias [name]...     List aliases
  backup                   Back up config files
  help                     Show this help message
  version                  Show version information

```

---
## Config Files

Config files are in ~/.config/zsh and include (as of now):

  - init.zsh: loads all the other command files
  - path.zsh: used by the path manager
  - alias.zsh: used by the alias manager
It is recommended not to edit these files manually
---
## Building from source 

```
git clone https://github.com/kirprapfr/zsh_utils.git
cd zsh_utils
cargo build --release
```

---

## License

This project is licensed under the Apache License 2.0. See the [LICENSE](LICENSE) file for details.

Copyright 2027 kirprapfr.
