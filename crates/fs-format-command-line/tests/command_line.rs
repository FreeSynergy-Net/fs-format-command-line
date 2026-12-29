//! The command-line format: the four golden command bytes of the command crate, the mode rule, every refusal, the
//! answer lines.

use fs_core_command::{AnswerValue, CodeWord, CommandAnswer, Mode, Refusal, RefusalCode, encode};
use fs_core_value::BasicType;
use fs_format_command_line::{CommandLineError, Problem, answer_lines, default_mode, parse};
use fs_format_target::Fault;

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

// The golden bytes of `fs-core-command` 0.3.0 (tests/command.rs, rows CM-10 to CM-13: GOLDEN_WORD, GOLDEN_OBJECT, GOLDEN_PROGRAM,
// GOLDEN_WORKFLOW), the same constants byte for byte, for params name="\u{e4}b" and a="1". They differ from the 0.1.0 bytes only by the
// version byte (01 to 02), the domain tag (`/1` to `/2`) and the kind byte of each text param (00); they are not copied from a run.
const GOLDEN_WORD: &str = "020000000c66732d636f6d6d616e642f320000000000056576656e740000000663726561746500020000000161000000000131000000046e616d650000000003c3a462";
const GOLDEN_OBJECT: &str = "020000000c66732d636f6d6d616e642f320101000000045461736b01934f5e7b3c7a118c2d123456789abc00020000000161000000000131000000046e616d650000000003c3a462";
const GOLDEN_PROGRAM: &str = "020000000c66732d636f6d6d616e642f3200020000000963616c656e646172730100000007636f6d7061637400020000000161000000000131000000046e616d650000000003c3a462";
const GOLDEN_WORKFLOW: &str = "020000000c66732d636f6d6d616e642f3201030000000d7765656b6c792d72657669657700020000000161000000000131000000046e616d650000000003c3a462";

fn hex(arguments: &[&str]) -> String {
    use std::fmt::Write;
    let bytes = encode(&parse(arguments).unwrap()).unwrap();
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn problem(arguments: &[&str]) -> Problem {
    parse(arguments).unwrap_err().problem().clone()
}

#[test]
fn the_word_gives_the_golden_bytes() {
    assert_eq!(hex(&["fs:event.create?name=%C3%A4b&a=1"]), GOLDEN_WORD);
}

#[test]
fn the_object_gives_the_golden_bytes() {
    assert_eq!(
        hex(&[&format!("fs:object/Task/{ID}?a=1&name=%C3%A4b")]),
        GOLDEN_OBJECT
    );
}

#[test]
fn the_program_gives_the_golden_bytes_with_act_and_the_flag_in_either_place() {
    let text = "fs:program/calendars?frontend=compact&name=%C3%A4b&a=1";
    assert_eq!(hex(&["--act", text]), GOLDEN_PROGRAM);
    assert_eq!(hex(&[text, "--act"]), GOLDEN_PROGRAM);
}

#[test]
fn the_workflow_gives_the_golden_bytes_with_render() {
    assert_eq!(
        hex(&["--render", "fs:workflow/weekly-review?name=%C3%A4b&a=1"]),
        GOLDEN_WORKFLOW
    );
}

#[test]
fn the_link_default_modes() {
    let mode = |text: &str| parse([text]).unwrap().mode();
    assert_eq!(mode("fs:event.create"), Mode::Act);
    assert_eq!(mode("fs:workflow/w"), Mode::Act);
    assert_eq!(mode(&format!("fs:object/Task/{ID}")), Mode::Render);
    assert_eq!(mode("fs:program/tasks"), Mode::Render);
    let command = parse(["fs:event.create"]).unwrap();
    assert_eq!(default_mode(command.target()), Mode::Act);
}

#[test]
fn the_flag_overrides_the_default() {
    assert_eq!(
        parse(["--render", "fs:event.create"]).unwrap().mode(),
        Mode::Render
    );
    assert_eq!(
        parse(["--act", "fs:program/tasks"]).unwrap().mode(),
        Mode::Act
    );
}

#[test]
fn owned_strings_are_taken_too() {
    let arguments = vec!["fs:event.create".to_owned()];
    assert!(parse(arguments).is_ok());
}

#[test]
fn the_arguments_are_exact() {
    assert_eq!(problem(&[]), Problem::Empty);
    assert_eq!(problem(&["--act"]), Problem::Empty);
    assert_eq!(problem(&["fs:a.b", "fs:c.d"]), Problem::SeveralTexts);
    assert_eq!(problem(&["--verbose", "fs:a.b"]), Problem::UnknownOption);
    assert_eq!(
        problem(&["--act", "--render", "fs:a.b"]),
        Problem::SeveralModes
    );
    assert_eq!(
        problem(&["--act", "--act", "fs:a.b"]),
        Problem::SeveralModes
    );
}

#[test]
fn a_text_that_is_not_fs_is_refused_here() {
    let Problem::Target(error) = problem(&["https://example.org"]) else {
        panic!("not a target problem")
    };
    assert_eq!(error.fault(), Fault::NotCommand);
}

#[test]
fn a_refused_text_gives_command_line_syntax_with_the_place() {
    let error: CommandLineError = parse(["fs:a.b?x=1&x=2"]).unwrap_err();
    let refusal = error.refusal();
    assert_eq!(refusal.code.as_text(), "command-line-syntax");
    assert_eq!(
        refusal.detail.as_deref(),
        Some("parameter given twice (parameter `x`)")
    );
    let refusal = parse(["--act", "--render", "fs:a.b"])
        .unwrap_err()
        .refusal();
    assert_eq!(refusal.code.as_text(), "command-line-syntax");
    assert_eq!(refusal.detail.as_deref(), Some("more than one mode option"));
}

#[test]
fn the_answer_lines() {
    let id = ID.parse().unwrap();
    assert_eq!(
        answer_lines(&CommandAnswer::Record(id)),
        [format!("record: {ID}")]
    );
    assert_eq!(
        answer_lines(&CommandAnswer::Object(id)),
        [format!("object: {ID}")]
    );
    let output = |kind, text| {
        answer_lines(&CommandAnswer::Output(
            AnswerValue::new(kind, text).unwrap(),
        ))
    };
    assert_eq!(output(BasicType::Text, "hi"), ["output: text: hi"]);
    assert_eq!(
        output(
            BasicType::MultilineText,
            "a
b"
        ),
        ["output: multilineText: a\\nb"]
    );
    let refused = |code, detail: Option<&str>| {
        answer_lines(&CommandAnswer::Refused(Refusal {
            code,
            detail: detail.map(str::to_owned),
        }))
    };
    assert_eq!(
        refused(RefusalCode::WordUnknown, None),
        ["refused: word-unknown"]
    );
    let door = RefusalCode::Door(CodeWord::parse("forbidden").unwrap());
    assert_eq!(
        refused(door, Some("a\nb")),
        ["refused: forbidden", "detail: a\\nb"]
    );
}

#[test]
fn a_standard_name_gives_the_same_bytes_as_our_word() {
    assert_eq!(hex(&["fs:event.createItem?name=%C3%A4b&a=1"]), GOLDEN_WORD);
}
