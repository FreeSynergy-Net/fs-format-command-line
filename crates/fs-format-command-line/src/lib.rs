//! The command-line format: the arguments after the program name become the one [`Command`]; the answer becomes lines.
//!
//! The input is one `fs:` text (the grammar of `fs-format-target`) and optionally one of `--act` or `--render`.
//! Without the flag the mode follows the link default, said once here: a word or a workflow is `Act`, an object or a
//! program is `Render`. Taking the program name from argv0 (`tasks`, `fs-tasks`) is the starter's job, not this format's.
//!
//! Pattern: Interpreter - arguments read into the one command; Adapter - the answer written back as plain lines.
//!
//! [`Command`]: fs_core_command::Command

mod answer;
mod error;
mod escape;
mod read;

pub use answer::answer_lines;
pub use error::{CommandLineError, Problem};
pub use escape::unescape_line;
pub use read::{default_mode, parse};

/// The format name in refusal codes: `command-line-syntax`.
pub const FORMAT_NAME: &str = "command-line";
