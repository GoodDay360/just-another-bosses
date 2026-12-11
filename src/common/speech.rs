//! A boss speaking to the players near it: its words in chat, and a short word large in the
//! middle of their screen. Vanilla `/tellraw` and `/title`, so vanilla clients show them.
//!
//! Commands run as the boss (or, when it's gone, a short-lived helper at its spot): an entity
//! that isn't a player runs them silently, so no command feedback reaches anyone, and `@a`
//! selectors measure distance from it. Flavour only: never explain a moveset (see "Keep it a
//! mystery" in `CLAUDE.md`).
use mod_api::{EntityRef, PermissionLevel, ServerHost};

use crate::common::fx;

/// The colour of a boss's words when its config names none or a colour chat doesn't have.
pub const DEFAULT_COLOR: &str = "red";
/// The colours chat has by name; `#RRGGBB` works too.
const COLORS: &[&str] = &[
    "black",
    "dark_blue",
    "dark_green",
    "dark_aqua",
    "dark_red",
    "dark_purple",
    "gold",
    "gray",
    "dark_gray",
    "blue",
    "green",
    "aqua",
    "red",
    "light_purple",
    "yellow",
    "white",
];

/// `name` when chat has that colour, else [`DEFAULT_COLOR`].
fn color(name: &str) -> &str {
    let name = name.trim();
    let hex = name.len() == 7
        && name.starts_with('#')
        && name[1..].chars().all(|c| c.is_ascii_hexdigit());
    if hex || COLORS.contains(&name) {
        name
    } else {
        DEFAULT_COLOR
    }
}
/// The title's fade in, stay and fade out, in ticks.
const TITLE_TIMES: (i32, i32, i32) = (10, 50, 20);

/// `speaker` says `line`, in `text_color`, to every player within `reach` of `source`:
/// `big|words` shows `big` large in the middle of their screen (keep it short) and puts
/// `words` in their chat after the speaker's name; a line with no `|` is chat alone. Nothing
/// for an empty line.
pub fn say(
    host: &mut dyn ServerHost,
    source: EntityRef,
    reach: f64,
    speaker: &str,
    line: &str,
    text_color: &str,
) {
    let (big, words) = split(line);
    if !big.is_empty() {
        title(host, source, reach, big, "", text_color);
    }
    if words.is_empty() {
        return;
    }
    let c = color(text_color);
    let text = format!(
        "[{{\"text\":\"{}: \",\"color\":\"{c}\",\"bold\":true}},{{\"text\":\"{}\",\"color\":\"{c}\",\"italic\":true}}]",
        escape(speaker),
        escape(words)
    );
    run(host, source, &format!("tellraw {} {text}", near(reach)));
}

/// A chat line shown only to `who` (no center text), in `text_color`.
pub fn tell(host: &mut dyn ServerHost, who: EntityRef, line: &str, text_color: &str) {
    let c = color(text_color);
    let text = format!("{{\"text\":\"{}\",\"color\":\"{c}\"}}", escape(line));
    run(host, who, &format!("tellraw @s {text}"));
}

/// A line's big text and its chat words (see [`say`]).
fn split(line: &str) -> (&str, &str) {
    match line.split_once('|') {
        Some((big, words)) => (big.trim(), words.trim()),
        None => ("", line.trim()),
    }
}

/// Shows `title` (and `subtitle` under it) in the middle of the screen of every player within
/// `reach` of `source`. Nothing when both are empty.
pub fn title(
    host: &mut dyn ServerHost,
    source: EntityRef,
    reach: f64,
    title: &str,
    subtitle: &str,
    text_color: &str,
) {
    let c = color(text_color);
    if title.trim().is_empty() && subtitle.trim().is_empty() {
        return;
    }
    let who = near(reach);
    let (fade_in, stay, fade_out) = TITLE_TIMES;
    run(
        host,
        source,
        &format!("title {who} times {fade_in} {stay} {fade_out}"),
    );
    if !subtitle.trim().is_empty() {
        let line = format!(
            "{{\"text\":\"{}\",\"color\":\"{c}\",\"italic\":true}}",
            escape(subtitle)
        );
        run(host, source, &format!("title {who} subtitle {line}"));
    }
    // The title line shows them both (an empty one shows the subtitle alone).
    let line = format!("{{\"text\":\"{}\",\"color\":\"{c}\"}}", escape(title));
    run(host, source, &format!("title {who} title {line}"));
}

/// Runs `speak` as a helper standing at `at`: for a boss that isn't there (between phases).
/// Nothing when the spot isn't loaded.
pub fn at(
    host: &mut dyn ServerHost,
    dimension: &str,
    at: [f64; 3],
    speak: impl FnOnce(&mut dyn ServerHost, EntityRef),
) {
    let nbt = fx::marker();
    let Some(id) = fx::summon_helper(host, dimension, "minecraft:text_display", at, nbt) else {
        return;
    };
    if let Some(entity) = host.entity(id) {
        speak(host, entity);
    }
    fx::discard_helper(host, id);
}

fn run(host: &mut dyn ServerHost, source: EntityRef, command: &str) {
    let _ = source.run_command(host, command, PermissionLevel::Gamemasters);
}

/// Every player within `reach` blocks of the command's source.
fn near(reach: f64) -> String {
    format!("@a[distance=..{reach:.0}]")
}

/// `text` as the inside of a JSON string.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_and_backslashes_cannot_break_out_of_the_text() {
        assert_eq!(escape(r#"say "hi" \o/"#), r#"say \"hi\" \\o/"#);
        assert_eq!(escape("a\u{7}b"), "ab");
    }

    #[test]
    fn a_line_splits_into_big_text_and_chat() {
        assert_eq!(split("Reborn | Every soul..."), ("Reborn", "Every soul..."));
        assert_eq!(split(" Just words "), ("", "Just words"));
        assert_eq!(split("Free...|"), ("Free...", ""));
    }

    #[test]
    fn only_colours_chat_has_are_used() {
        assert_eq!(color("dark_purple"), "dark_purple");
        assert_eq!(color(" #A020F0 "), "#A020F0");
        assert_eq!(color("purple"), DEFAULT_COLOR);
        assert_eq!(color("\"},{\"text\":\"x"), DEFAULT_COLOR);
    }
}
