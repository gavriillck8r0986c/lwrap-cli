//! Greedy word wrapping. Words are never split unless they are wider than
//! the target width and breaking is enabled.

use crate::index::{BreakCache, WordIndex};

#[derive(Debug, Clone)]
pub struct WrapOptions {
    pub width: usize,
    pub break_long_words: bool,
}

impl Default for WrapOptions {
    fn default() -> Self {
        WrapOptions { width: 72, break_long_words: true }
    }
}

#[derive(Debug)]
pub struct WrapReport {
    pub text: String,
    pub lines: usize,
    pub index: WordIndex,
}

pub fn wrap_text(input: &str, opts: &WrapOptions) -> WrapReport {
    let width = opts.width.max(1);
    let mut cache = BreakCache::new();
    let mut index = WordIndex::new();
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_len = 0usize;

    for raw in input.lines() {
        if raw.trim().is_empty() {
            flush(&mut lines, &mut current, &mut current_len);
            lines.push(String::new());
            continue;
        }
        for word in raw.split_whitespace() {
            index.observe(word);
            let wlen = word.chars().count();
            if wlen > width && opts.break_long_words {
                flush(&mut lines, &mut current, &mut current_len);
                lines.extend(split_word(word, width, &mut cache));
                continue;
            }
            if current_len == 0 {
                current.push_str(word);
                current_len = wlen;
            } else if current_len + 1 + wlen <= width {
                current.push(' ');
                current.push_str(word);
                current_len += 1 + wlen;
            } else {
                flush(&mut lines, &mut current, &mut current_len);
                current.push_str(word);
                current_len = wlen;
            }
        }
    }
    flush(&mut lines, &mut current, &mut current_len);

    let line_count = lines.len();
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    WrapReport { text, lines: line_count, index }
}

fn flush(lines: &mut Vec<String>, current: &mut String, current_len: &mut usize) {
    if *current_len > 0 {
        lines.push(std::mem::take(current));
        *current_len = 0;
    }
}

fn split_word(word: &str, width: usize, cache: &mut BreakCache) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    let cuts = cache.offsets(chars.len(), width).to_vec();
    let mut pieces = Vec::with_capacity(cuts.len());
    let mut start = 0usize;
    for end in cuts {
        if end > start {
            pieces.push(chars[start..end].iter().collect());
        }
        start = end;
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(width: usize) -> WrapOptions {
        WrapOptions { width, break_long_words: true }
    }

    #[test]
    fn keeps_words_intact() {
        let report = wrap_text("the quick brown fox jumps", &opts(12));
        assert_eq!(report.text, "the quick\nbrown fox\njumps\n");
    }

    #[test]
    fn breaks_words_wider_than_line() {
        let report = wrap_text("abcdefghij", &opts(4));
        assert_eq!(report.text, "abcd\nefgh\nij\n");
    }

    #[test]
    fn keeps_blank_lines() {
        let report = wrap_text("one\n\ntwo", &opts(20));
        assert_eq!(report.text, "one\n\ntwo\n");
        assert_eq!(report.lines, 3);
    }

    #[test]
    fn honours_no_break_flag() {
        let report = wrap_text("aa bbbbbbbb cc", &WrapOptions { width: 4, break_long_words: false });
        assert_eq!(report.text, "aa\nbbbbbbbb\ncc\n");
    }

    #[test]
    fn index_records_longest_word() {
        let report = wrap_text("tiny extraordinarily", &opts(40));
        assert_eq!(report.index.longest(), 15);
    }
}
