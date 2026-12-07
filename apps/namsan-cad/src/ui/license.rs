//! The open-source licenses screen: the generated notices text (`assets/licenses.txt`, built by
//! `tools/gen-licenses.sh`) in a scrolling monospace list. The text is wrapped to the width in
//! characters and drawn row by row, so a 70 KB text costs a screenful per frame.

use egui::{Align2, Color32, FontFamily, FontId, ScrollArea, Sense, Ui, vec2};

use super::tokens::Palette;

/// The notices, embedded in the app.
pub const TEXT: &str = include_str!("../../assets/licenses.txt");

const FONT_SIZE: f32 = 11.5;
/// Height of one text row.
const LINE_H: f32 = 16.0;
/// Width of a monospace character as a fraction of the font size (Hack: 0.6).
const CHAR_W: f32 = 0.6;

#[derive(Default)]
pub struct State {
    lines: Vec<String>,
    cols: usize,
}

/// `text` broken into lines of at most `cols` characters: at spaces where possible, inside a
/// word when it is longer than a line. Blank lines and line order are kept.
pub fn wrap(text: &str, cols: usize) -> Vec<String> {
    let cols = cols.max(8);
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        if line.chars().count() <= cols {
            out.push(line.to_owned());
            continue;
        }
        // Keep the indentation of continuation lines small and equal to the first line's.
        let indent: String = line.chars().take_while(|c| *c == ' ').take(cols / 4).collect();
        let mut cur = String::new();
        for word in line.split_whitespace() {
            let mut word = word;
            loop {
                let used = cur.chars().count();
                let need = word.chars().count();
                if used == 0 && need <= cols - indent.len() {
                    cur = format!("{indent}{word}");
                    break;
                } else if used > 0 && used + 1 + need <= cols {
                    cur.push(' ');
                    cur.push_str(word);
                    break;
                } else if used > 0 {
                    out.push(std::mem::take(&mut cur));
                } else {
                    // A word longer than a line: cut it.
                    let take = cols - indent.len();
                    let at = word.char_indices().nth(take).map_or(word.len(), |(i, _)| i);
                    out.push(format!("{indent}{}", &word[..at]));
                    word = &word[at..];
                    if word.is_empty() {
                        break;
                    }
                }
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    out
}

/// Draw the text; `height` is what the list may take.
pub fn body(ui: &mut Ui, st: &mut State, height: f32) {
    let p = Palette::get();
    let cols = (ui.available_width() / (FONT_SIZE * CHAR_W)).floor() as usize;
    if st.lines.is_empty() || st.cols != cols {
        st.lines = wrap(TEXT, cols);
        st.cols = cols;
    }
    let font = FontId::new(FONT_SIZE, FontFamily::Monospace);
    ScrollArea::vertical().max_height((height - 60.0).max(LINE_H * 4.0)).auto_shrink([false, false]).show_rows(ui, LINE_H, st.lines.len(), |ui, range| {
        for n in range {
            let line = &st.lines[n];
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), LINE_H), Sense::hover());
            let ink: Color32 = if line.starts_with("== ") || n == 0 { p.accent } else { p.text };
            ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, line, font.clone(), ink);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_lines_and_blank_lines_are_kept() {
        assert_eq!(wrap("abc\n\ndef", 20), vec!["abc", "", "def"]);
    }

    #[test]
    fn long_lines_break_at_spaces_within_the_width() {
        let out = wrap("one two three four five six seven", 14);
        assert!(out.iter().all(|l| l.chars().count() <= 14), "{out:?}");
        assert_eq!(out.join(" ").split_whitespace().collect::<Vec<_>>().join(" "), "one two three four five six seven");
    }

    #[test]
    fn a_word_longer_than_a_line_is_cut() {
        let out = wrap(&"x".repeat(30), 10);
        assert!(out.len() >= 3 && out.iter().all(|l| l.chars().count() <= 10), "{out:?}");
        assert_eq!(out.concat().len(), 30);
    }

    #[test]
    fn the_embedded_text_has_the_expected_sections() {
        assert!(TEXT.contains("== 1. CADCraft notice =="));
        assert!(TEXT.contains("== 2. Rust libraries"));
        assert!(TEXT.contains("== 3. Licence texts =="));
        assert!(TEXT.contains("Used by ("));
        assert!(TEXT.contains("NanumGothic"));
        assert!(TEXT.contains("SIL OPEN FONT LICENSE"));
        assert!(TEXT.contains("Permission is hereby granted, free of charge"));
        assert!(TEXT.contains("Copyright"));
        assert!(TEXT.contains("Mozilla Public License"));
        assert!(TEXT.contains("Apache License"));
        let lines = wrap(TEXT, 44);
        assert!(lines.len() > 1000 && lines.iter().all(|l| l.chars().count() <= 44));
    }
}
