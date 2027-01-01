use crate::generate_method;
use crate::zsh_fs_tools;

generate_method!(
    add_alias,
    args, //arg 1 is what the alias whill be called and the rest is the command
    {}
);
