use std::env;

// Wrap text with ANSI color/style if enabled.
// `code` is an ANSI SGR code like "32" (green), "1" (bold), or compound like "1;36".
// Colors are disabled if NO_COLOR is set in the environment.
pub fn color(code: &str, text: &str) -> String {
    if env::var_os("NO_COLOR").is_some() || code.is_empty() {
        return text.to_string();
    }
    format!("\x1b[{}m{}\x1b[0m", code, text)
}

