//! Why the arguments are refused.
//!
//! Pattern: Value Object - a closed list of problems; the target's own refusal is carried through unchanged.

use std::fmt;

use fs_core_command::{CommandError, FormatName, Refusal, RefusalCode};
use fs_format_target::TargetError;

use crate::FORMAT_NAME;

/// What is wrong with the arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// No argument at all.
    Empty,
    /// More than one `fs:` text.
    SeveralTexts,
    /// An option other than `--act` and `--render`.
    UnknownOption,
    /// Both `--act` and `--render`, or one of them twice.
    SeveralModes,
    /// The `fs:` text is refused by the target grammar.
    Target(TargetError),
    /// The command is over a bound of the command crate.
    Command(CommandError),
    /// An escaped line has a lone backslash, an unknown escape or a bad `\\u{..}`.
    BadEscape,
    /// An escaped line is well formed but is not the one `one_line` writes for its text.
    NotCanonical,
}

/// A refused command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLineError {
    problem: Problem,
}

impl CommandLineError {
    pub(crate) const fn new(problem: Problem) -> Self {
        Self { problem }
    }

    /// What is wrong.
    #[must_use]
    pub const fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The refusal `command-line-syntax` with the failing place as its detail.
    ///
    /// # Panics
    /// Never: the format name is a checked kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        match &self.problem {
            Problem::Target(error) => error.refusal(&format),
            other => Refusal {
                code: RefusalCode::FormatSyntax(format),
                detail: Some(other.to_string()),
            },
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("no argument"),
            Self::SeveralTexts => f.write_str("more than one fs: text"),
            Self::UnknownOption => f.write_str("unknown option"),
            Self::SeveralModes => f.write_str("more than one mode option"),
            Self::Target(error) => error.fmt(f),
            Self::Command(error) => error.fmt(f),
            Self::BadEscape => f.write_str("bad escape in a line"),
            Self::NotCanonical => {
                f.write_str("a line that is not the canonical escape of its text")
            }
        }
    }
}

impl fmt::Display for CommandLineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.problem.fmt(f)
    }
}

impl std::error::Error for CommandLineError {}
