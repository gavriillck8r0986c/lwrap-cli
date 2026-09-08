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
