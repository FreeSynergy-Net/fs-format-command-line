//! One text on one line, reversibly: the escape of a line and its inverse.
//!
//! Pattern: Codec - two plain functions, the inverse of each other; the text a module gives is unchecked, so what a
//! terminal would act on is written as an escape and never raw.

use fs_core_format::one_line;

use crate::Problem;

/// The text of a line written by [`one_line`]. It accepts exactly the lines `one_line` writes, so the two are inverse to each
/// other on both sides: `unescape_line(one_line(x)) == x` for every text, and `one_line(unescape_line(l)) == l` for every
/// line it accepts.
///
/// # Errors
/// [`Problem::BadEscape`] for a lone backslash at the end, an escape other than `\\`, `\n`, `\r`, `\t` and `\u{..}`, and a
/// `\u{..}` that is not one to six hexadecimal digits of a character; [`Problem::NotCanonical`] for a well-formed line that
/// [`one_line`] would not write (lower-case hex, leading zeros, an escape of a character that stays raw, `\u{9}` for a
/// tab): one text has exactly one line. The canonical width is the shortest upper-case hexadecimal (`\u{1B}`, `\u{61C}`).
pub fn unescape_line(line: &str) -> Result<String, Problem> {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => out.push(unicode(&mut chars)?),
            _ => return Err(Problem::BadEscape),
        }
    }
    if one_line(&out) == line {
        Ok(out)
    } else {
        Err(Problem::NotCanonical)
    }
}

/// The `{XXXX}` after `\u`.
fn unicode(chars: &mut std::str::Chars<'_>) -> Result<char, Problem> {
    if chars.next() != Some('{') {
        return Err(Problem::BadEscape);
    }
    let mut digits = String::new();
    loop {
        match chars.next() {
            Some('}') => break,
            Some(c) if c.is_ascii_hexdigit() && digits.len() < 6 => digits.push(c),
            _ => return Err(Problem::BadEscape),
        }
    }
    u32::from_str_radix(&digits, 16)
        .ok()
        .and_then(char::from_u32)
        .ok_or(Problem::BadEscape)
}
