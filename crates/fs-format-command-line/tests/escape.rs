//! The escape of a line: every category, the round trip over hostile text, and no raw control in the answer lines.

use fs_core_command::{AnswerValue, CommandAnswer, Refusal, RefusalCode};
use fs_core_format::one_line;
use fs_core_value::BasicType;
use fs_format_command_line::{Problem, answer_lines, unescape_line};

#[test]
fn plain_text_is_kept() {
    for text in [
        "",
        "hello world",
        "ä ö ü ß",
        "日本語 😀",
        "a/b:c;d=e",
        "~ \u{A0} \u{A1} \u{2000}",
    ] {
        assert_eq!(one_line(text), text);
    }
}

#[test]
fn a_backslash_is_doubled() {
    assert_eq!(one_line("a\\b"), "a\\\\b");
    assert_eq!(one_line("\\"), "\\\\");
}

#[test]
fn line_feed_carriage_return_and_tab_are_two_characters() {
    assert_eq!(one_line("a\nb\rc\td"), "a\\nb\\rc\\td");
}

#[test]
fn the_other_c0_controls_and_del_are_unicode_escapes() {
    assert_eq!(one_line("\u{0}"), "\\u{0}");
    assert_eq!(one_line("\u{1B}[31m"), "\\u{1B}[31m");
    assert_eq!(
        one_line("\u{7}\u{8}\u{B}\u{C}\u{E}\u{1F}"),
        "\\u{7}\\u{8}\\u{B}\\u{C}\\u{E}\\u{1F}"
    );
    assert_eq!(one_line("\u{7F}"), "\\u{7F}");
}

#[test]
fn the_c1_controls_are_unicode_escapes() {
    assert_eq!(one_line("\u{80}\u{9B}\u{9F}"), "\\u{80}\\u{9B}\\u{9F}");
}

#[test]
fn the_invisible_characters_are_unicode_escapes() {
    for (text, line) in [
        ("\u{200B}", "\\u{200B}"),
        ("\u{FEFF}", "\\u{FEFF}"),
        ("\u{2060}", "\\u{2060}"),
        ("\u{E0000}", "\\u{E0000}"),
        ("\u{E0041}", "\\u{E0041}"),
        ("\u{E007F}", "\\u{E007F}"),
        ("\u{E0100}", "\\u{E0100}"),
        ("\u{E01EF}", "\\u{E01EF}"),
        ("\u{34F}", "\\u{34F}"),
        ("\u{115F}", "\\u{115F}"),
        ("\u{1160}", "\\u{1160}"),
        ("\u{17B4}", "\\u{17B4}"),
        ("\u{17B5}", "\\u{17B5}"),
        ("\u{3164}", "\\u{3164}"),
        ("\u{FFA0}", "\\u{FFA0}"),
    ] {
        assert_eq!(one_line(text), line);
        assert_eq!(unescape_line(line).as_deref(), Ok(text));
    }
    // Left raw on purpose: the tag range ends at E007F, the emoji and Mongolian variation selectors are needed by their text.
    assert_eq!(one_line("\u{E0080}\u{E01F0}"), "\u{E0080}\u{E01F0}");
    assert_eq!(one_line("\u{FE0F}\u{180B}"), "\u{FE0F}\u{180B}");
}

#[test]
fn the_bidirectional_controls_are_unicode_escapes() {
    assert_eq!(
        one_line("\u{202A}\u{202B}\u{202C}\u{202D}\u{202E}"),
        "\\u{202A}\\u{202B}\\u{202C}\\u{202D}\\u{202E}"
    );
    assert_eq!(
        one_line("\u{2066}\u{2067}\u{2068}\u{2069}"),
        "\\u{2066}\\u{2067}\\u{2068}\\u{2069}"
    );
    assert_eq!(one_line("\u{200E}\u{200F}"), "\\u{200E}\\u{200F}");
}

#[test]
fn the_invisible_formatting_characters_are_unicode_escapes() {
    for (c, escaped) in [
        ('\u{AD}', "\\u{AD}"),
        ('\u{180E}', "\\u{180E}"),
        ('\u{2061}', "\\u{2061}"),
        ('\u{2062}', "\\u{2062}"),
        ('\u{2063}', "\\u{2063}"),
        ('\u{2064}', "\\u{2064}"),
        ('\u{FFF9}', "\\u{FFF9}"),
        ('\u{FFFA}', "\\u{FFFA}"),
        ('\u{FFFB}', "\\u{FFFB}"),
    ] {
        let text = c.to_string();
        assert_eq!(one_line(&text), escaped, "{c:?}");
        assert_eq!(unescape_line(escaped).unwrap(), text, "{c:?}");
        assert_eq!(fs_core_format::label_to_show(&text), escaped, "{c:?}");
    }
}

#[test]
fn the_joiners_and_the_neighbours_of_the_new_ranges_stay_raw() {
    let raw = "\u{AC}\u{AE}\u{180D}\u{180F}\u{200C}\u{200D}\u{2065}\u{FFF8}\u{FFFC}";
    assert_eq!(one_line(raw), raw);
}

#[test]
fn the_line_and_paragraph_separators_are_unicode_escapes() {
    assert_eq!(one_line("\u{2028}\u{2029}"), "\\u{2028}\\u{2029}");
}

#[test]
fn the_boundaries_of_the_ranges_are_exact() {
    assert_eq!(
        one_line("\u{A0}\u{20}\u{2027}\u{202F}\u{2065}\u{206A}\u{200D}\u{2010}"),
        "\u{A0}\u{20}\u{2027}\u{202F}\u{2065}\u{206A}\u{200D}\u{2010}"
    );
}

const HOSTILE: &[&str] = &[
    "",
    "\u{1B}[2J\u{1B}]0;title\u{7}",
    "\u{202E}txt.exe",
    "a\u{0}b",
    "line\r\nline",
    "\\n",
    "\\\\n\\u{41}",
    "\\u{1B}",
    "\u{85}\u{2028}x\u{2029}",
    "tab\tsep\\",
    "\u{2066}a\u{2069}\u{200F}",
    "x\u{61C}y",
    "ä😀\u{9B}31m",
];

#[test]
fn hostile_text_round_trips() {
    for text in HOSTILE {
        let line = one_line(text);
        assert_eq!(unescape_line(&line).as_deref(), Ok(*text), "{text:?}");
    }
}

#[test]
fn a_backslash_in_front_of_n_is_not_a_line_feed() {
    assert_eq!(one_line("\\n"), "\\\\n");
    assert_eq!(unescape_line("\\\\n").unwrap(), "\\n");
    assert_eq!(unescape_line("\\n").unwrap(), "\n");
}

#[test]
fn a_bad_escape_is_refused() {
    for bad in [
        "\\",
        "a\\",
        "\\x",
        "\\0",
        "\\u",
        "\\u41",
        "\\u{",
        "\\u{}",
        "\\u{41",
        "\\u{zz}",
        "\\u{1234567}",
        "\\u{D800}",
        "\\u{110000}",
        "\\ ",
        "\\u{ 41}",
    ] {
        assert_eq!(unescape_line(bad), Err(Problem::BadEscape), "{bad:?}");
    }
}

#[test]
fn a_non_canonical_form_is_refused() {
    for line in [
        "\\u{1b}",
        "\\u{41}",
        "\\u{001B}",
        "\\u{0009}",
        "\\u{9}",
        "\\u{a}",
        "\\u{5C}",
        "\\u{e4}",
        "\\u{061C}",
        "\\u{61c}",
        "a\\u{1b}\\u{1B}",
    ] {
        assert_eq!(unescape_line(line), Err(Problem::NotCanonical), "{line:?}");
    }
}

#[test]
fn the_canonical_width_is_the_shortest_upper_case_hex() {
    assert_eq!(one_line("\u{0}"), "\\u{0}");
    assert_eq!(one_line("\u{1B}"), "\\u{1B}");
    assert_eq!(one_line("\u{61C}"), "\\u{61C}");
    assert_eq!(one_line("\u{202E}"), "\\u{202E}");
    assert_eq!(unescape_line("\\u{0}").unwrap(), "\u{0}");
    assert_eq!(
        unescape_line("\\u{1B}\\u{61C}\\u{202E}").unwrap(),
        "\u{1B}\u{61C}\u{202E}"
    );
}

#[test]
fn the_arabic_letter_mark_is_a_bidirectional_control() {
    assert_eq!(one_line("a\u{61C}b"), "a\\u{61C}b");
    assert_eq!(
        one_line("\u{61B}\u{61D}"),
        "\u{61B}\u{61D}",
        "its neighbours stay raw"
    );
}

#[test]
fn a_canonical_line_is_written_back_unchanged() {
    for text in HOSTILE {
        let line = one_line(text);
        assert_eq!(one_line(&unescape_line(&line).unwrap()), line, "{text:?}");
    }
    for line in [
        "",
        "plain",
        "a\\nb",
        "\\\\n",
        "\\u{7F}\\u{85}",
        "\\t\\r",
        "\\u{61C}",
    ] {
        assert_eq!(one_line(&unescape_line(line).unwrap()), line, "{line:?}");
    }
}

fn raw_hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

#[test]
fn no_line_of_an_answer_holds_a_raw_control_or_bidirectional_character() {
    let hostile = "\u{1B}[2J\u{0}\r\n\t\u{85}\u{7F}\u{202E}\u{2066}\u{200F}\u{2028}end\\";
    let output =
        CommandAnswer::Output(AnswerValue::new(BasicType::MultilineText, hostile).unwrap());
    let refused = CommandAnswer::Refused(Refusal {
        code: RefusalCode::WordUnknown,
        detail: Some(hostile.to_owned()),
    });
    for answer in [output, refused] {
        let lines = answer_lines(&answer);
        assert_ne!(lines, Vec::<String>::new());
        for line in &lines {
            assert!(!line.chars().any(raw_hidden), "{line:?}");
        }
    }
    let detail = &answer_lines(&CommandAnswer::Refused(Refusal {
        code: RefusalCode::WordUnknown,
        detail: Some(hostile.to_owned()),
    }))[1];
    assert_eq!(
        unescape_line(detail.strip_prefix("detail: ").unwrap()).unwrap(),
        hostile
    );
}

#[test]
fn a_label_to_show_is_cut_at_a_character_boundary_and_never_inside_an_escape() {
    use fs_core_format::{LABEL_MAX, label_to_show};
    assert_eq!(label_to_show("a\u{202E}b"), "a\\u{202E}b");
    assert_eq!(label_to_show(&"é".repeat(300)).len(), 256);
    assert!(label_to_show(&"\u{202E}".repeat(100)).len() <= LABEL_MAX);
    assert!(label_to_show(&"\u{202E}".repeat(100)).ends_with('}'));
}
