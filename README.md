# lwrap-cli

Wrap fixed width text without breaking words. Reads a file or stdin, emits
lines no wider than the target width, and only splits a word when it is
wider than the whole line.

```
$ cat notes.txt
the quick brown fox jumps over the lazy dog and keeps running

$ lwrap-cli notes.txt --width 32
the quick brown fox jumps over
the lazy dog and keeps running
```

## How it works

Input is read as a whole, split into paragraphs on blank lines, and each
paragraph is filled greedily: a word joins the current line when it fits
with a single space, otherwise the line is flushed first. Words wider than
the width are cut into chunks of exactly `width` chars unless
`--no-break-words` is set. Splits are counted in chars, so UTF-8 text does
not get chopped mid-codepoint.

Break offsets are memoised in a `HashMap` keyed by `(len, width)`, so a
repeatedly used width costs one lookup per over-long word.

## Options

| flag | default | meaning |
| --- | --- | --- |
| `-w`, `--width <n>` | `72` | target line width, must be at least 1 |
| `--no-break-words` | off | let over-long words overflow |
| `--stats` | off | word length histogram on stderr |
| `-h`, `--help` | | usage |
| `-V`, `--version` | | version |

`--width=40` and `-w 40` are equivalent.

## Input and output

`-` reads stdin. Output goes to stdout with a trailing newline; blank input
lines are preserved as blank output lines.

```
$ printf 'aaaa bbbb cccc\n' | lwrap-cli - -w 9
aaaa bbbb
cccc
```

`--stats` keeps stdout clean:

```
$ lwrap-cli notes.txt -w 20 --stats > /dev/null
lines: 12
words: 214
longest: 18
length count
  2   31
  3   58
```

Exit codes: `0` success, `1` read or write failure, `2` bad arguments.

## Project layout

```
src/main.rs   argument parsing, io, stats output
src/wrap.rs   greedy filler and long word splitting
src/index.rs  word length counts and the break offset cache
```

## Development

```
git clone https://github.com/gavriillck8r0986c/lwrap-cli
cd lwrap-cli
cargo test
cargo run -- notes.txt --width 40
```

Rust std only, no dependencies. Tests sit next to the code in
`#[cfg(test)]` modules.

## Limits

Width is counted in chars, not display columns, so wide CJK glyphs and
combining marks are not laid out perfectly. There is no hyphenation.
