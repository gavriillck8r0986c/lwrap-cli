//! Small indexes used by the wrapper: word length counts and a cache of
//! break offsets for words wider than the target line.

use std::collections::HashMap;

/// Counts how often each word length appears in the input.
#[derive(Debug, Default)]
pub struct WordIndex {
    lengths: HashMap<usize, usize>,
    total: usize,
}

impl WordIndex {
    pub fn new() -> Self {
        WordIndex::default()
    }

    /// Record one word. Length is counted in chars, not bytes.
    pub fn observe(&mut self, word: &str) {
        let len = word.chars().count();
        *self.lengths.entry(len).or_insert(0) += 1;
        self.total += 1;
    }

    pub fn count_for(&self, len: usize) -> usize {
        self.lengths.get(&len).copied().unwrap_or(0)
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn longest(&self) -> usize {
        self.lengths.keys().copied().max().unwrap_or(0)
    }

    /// Lengths with counts, ascending. Used by the --stats flag.
    pub fn histogram(&self) -> Vec<(usize, usize)> {
        let mut pairs: Vec<(usize, usize)> = self.lengths.iter().map(|(k, v)| (*k, *v)).collect();
        pairs.sort_unstable();
        pairs
    }
}

/// Memoised split points for over-long words.
#[derive(Debug, Default)]
pub struct BreakCache {
    chunks: HashMap<(usize, usize), Vec<usize>>,
}

impl BreakCache {
    pub fn new() -> Self {
        BreakCache::default()
    }

    /// Char offsets at which a word of `len` chars is cut for `width`.
    pub fn offsets(&mut self, len: usize, width: usize) -> &[usize] {
        let width = width.max(1);
        self.chunks.entry((len, width)).or_insert_with(|| {
            let mut cuts = Vec::new();
            let mut pos = width;
            while pos < len {
                cuts.push(pos);
                pos += width;
            }
            cuts.push(len);
            cuts
        })
    }

    pub fn len(&self) -> usize {
        self.chunks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_word_lengths() {
        let mut index = WordIndex::new();
        index.observe("ab");
        index.observe("cd");
        index.observe("wrap");
        assert_eq!(index.count_for(2), 2);
        assert_eq!(index.count_for(4), 1);
        assert_eq!(index.total(), 3);
        assert_eq!(index.longest(), 4);
    }

    #[test]
    fn histogram_is_sorted() {
        let mut index = WordIndex::new();
        index.observe("abcd");
        index.observe("a");
        assert_eq!(index.histogram(), vec![(1, 1), (4, 1)]);
    }

    #[test]
    fn cache_reuses_cut_points() {
        let mut cache = BreakCache::new();
        assert_eq!(cache.offsets(10, 4).to_vec(), vec![4, 8, 10]);
        assert_eq!(cache.offsets(10, 4).to_vec(), vec![4, 8, 10]);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn cache_handles_short_words() {
        let mut cache = BreakCache::new();
        assert_eq!(cache.offsets(2, 8).to_vec(), vec![2]);
        assert_eq!(cache.len(), 1);
    }
}
