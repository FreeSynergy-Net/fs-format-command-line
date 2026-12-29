//! Reading the arguments into a command.
//!
//! Pattern: Interpreter - flags and one text are separated, the text is handed to the target grammar.

use fs_core_command::{Command, Mode, Target};
use fs_format_target::parse as parse_target;

use crate::error::{CommandLineError, Problem};

const ACT: &str = "--act";
const RENDER: &str = "--render";

/// The mode a link has without a flag: an object or a program is shown (`Render`), a word or a workflow is done (`Act`).
#[must_use]
pub const fn default_mode(target: &Target) -> Mode {
    match target {
        Target::Object { .. } | Target::Program { .. } => Mode::Render,
        _ => Mode::Act,
    }
}

fn flag(argument: &str) -> Result<Option<Mode>, CommandLineError> {
    match argument {
        ACT => Ok(Some(Mode::Act)),
        RENDER => Ok(Some(Mode::Render)),
        option if option.starts_with("--") => Err(CommandLineError::new(Problem::UnknownOption)),
        _ => Ok(None),
    }
}

/// The command of the arguments after the program name: one `fs:` text and at most one of `--act` or `--render`.
///
/// # Errors
/// A [`CommandLineError`] for no text, two texts, an unknown option, two mode options, a refused text or a bound.
pub fn parse<I, S>(arguments: I) -> Result<Command, CommandLineError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut text: Option<String> = None;
    let mut mode: Option<Mode> = None;
    for argument in arguments {
        let argument = argument.as_ref();
        let taken = match flag(argument)? {
            Some(found) => mode
                .replace(found)
                .is_some()
                .then_some(Problem::SeveralModes),
            None => text
                .replace(argument.to_owned())
                .is_some()
                .then_some(Problem::SeveralTexts),
        };
        if let Some(problem) = taken {
            return Err(CommandLineError::new(problem));
        }
    }
    let text = text.ok_or_else(|| CommandLineError::new(Problem::Empty))?;
    let (target, params) =
        parse_target(&text).map_err(|e| CommandLineError::new(Problem::Target(e)))?;
    let mode = mode.unwrap_or_else(|| default_mode(&target));
    Command::new(mode, target, params).map_err(|e| CommandLineError::new(Problem::Command(e)))
}
