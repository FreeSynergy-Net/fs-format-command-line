//! The export side: the answer of a command as text lines.
//!
//! Pattern: Adapter - the one answer object is written as plain `key: value` lines for a stream.

use fs_core_command::CommandAnswer;
use fs_core_format::one_line;

/// The lines of `answer`: `record: <id>`, `object: <id>`, `output: <kind>: <text>`, or `refused: <code>` with a
/// `detail: <text>` line when there is one. A text is written by [`one_line`], so no raw control or bidirectional character
/// reaches a terminal and a line can be read back with [`unescape_line`](crate::unescape_line).
#[must_use]
pub fn answer_lines(answer: &CommandAnswer) -> Vec<String> {
    match answer {
        CommandAnswer::Record(id) => vec![format!("record: {id}")],
        CommandAnswer::Object(id) => vec![format!("object: {id}")],
        CommandAnswer::Output(value) => {
            vec![format!(
                "output: {}: {}",
                value.kind().word(),
                one_line(value.text())
            )]
        }
        CommandAnswer::Refused(refusal) => {
            let mut lines = vec![format!("refused: {}", refusal.code.as_text())];
            if let Some(detail) = &refusal.detail {
                lines.push(format!("detail: {}", one_line(detail)));
            }
            lines
        }
        _ => vec!["answer: unknown".to_owned()],
    }
}
