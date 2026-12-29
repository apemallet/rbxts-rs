//! `util/createJsxString.ts`

use std::fmt::Write;

use rbxts_luau::{Expr, Quote, create};

/// JSX text, or a quoted JSX attribute, as a Luau string whose value is exactly `text`: backslashes, the quote and
/// control characters are escaped.
pub fn create_jsx_string(text: &str, quote: Quote) -> Expr {
    let quote_character = if quote == Quote::Single { '\'' } else { '"' };
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            // decoded entities can contain literal control characters
            '\x00'..='\x1f' | '\x7f' => {
                let _ = write!(escaped, "\\x{:02x}", u32::from(character));
            }
            _ => {
                if character == quote_character {
                    escaped.push('\\');
                }
                escaped.push(character);
            }
        }
    }
    // decoded text needs quoted escapes even when it contains both quote characters
    create::string_quoted(escaped, quote)
}
