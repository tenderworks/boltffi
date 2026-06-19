use heck::{ToShoutySnakeCase, ToSnakeCase, ToUpperCamelCase};

/// Public Ruby method names. Keywords are allowed in method-definition and
/// receiver-call position (`def yield; end`, `obj.yield`), so do not escape
/// them here.
pub fn method_name(s: &str) -> String {
    s.to_snake_case()
}

/// Ruby local/parameter names. Keywords are not valid here, so escape them
/// without changing the public Ruby API name.
pub fn local_name(s: &str) -> String {
    let snake = s.to_snake_case();
    if is_keyword(&snake) {
        format!("{snake}_")
    } else {
        snake
    }
}

/// C identifier stem used inside generated native glue. Always project-prefix
/// so Ruby method names like `yield` do not collide with Ruby's C API (`rb_yield`).
pub fn c_ident(s: &str) -> String {
    format!("boltffi_ruby_{}", local_name(s))
}

pub fn class_name(s: &str) -> String {
    s.to_upper_camel_case()
}

pub fn const_name(s: &str) -> String {
    s.to_shouty_snake_case()
}

fn is_keyword(s: &str) -> bool {
    matches!(
        s,
        "begin"
            | "end"
            | "class"
            | "module"
            | "def"
            | "do"
            | "if"
            | "else"
            | "elsif"
            | "unless"
            | "while"
            | "until"
            | "for"
            | "in"
            | "return"
            | "yield"
            | "self"
            | "nil"
            | "true"
            | "false"
            | "and"
            | "or"
            | "not"
            | "rescue"
            | "ensure"
            | "retry"
            | "redo"
            | "super"
            | "then"
            | "case"
            | "when"
            | "break"
            | "next"
            | "alias"
            | "defined"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_names_preserve_ruby_keywords() {
        assert_eq!(method_name("yield"), "yield");
        assert_eq!(method_name("class"), "class");
    }

    #[test]
    fn local_names_escape_ruby_keywords() {
        assert_eq!(local_name("yield"), "yield_");
        assert_eq!(local_name("class"), "class_");
        assert_eq!(local_name("send"), "send");
    }

    #[test]
    fn c_idents_are_prefixed_and_keyword_safe() {
        assert_eq!(c_ident("yield"), "boltffi_ruby_yield_");
    }
}
