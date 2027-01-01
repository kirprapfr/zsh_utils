#[macro_export]
macro_rules! generate_method {
    ($name:ident, $args:ident, $action:block) => {
        pub fn $name($args: Vec<String>) {
            $action
        }
    };
}
