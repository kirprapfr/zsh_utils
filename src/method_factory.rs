macro_rules! generate_method {
    ($name:ident,$action:expression) => {
        fn $name(args: Vec<String>) {
            $action
        }
    };
}
