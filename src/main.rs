mod index;
mod wrap;

use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use wrap::{wrap_text, WrapOptions};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Config {
    source: String,
    opts: WrapOptions,
    stats: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run(args: &[String]) -> Result<(), u8> {
    let config = match parse_args(args) {
        Ok(Some(config)) => config,
        Ok(None) => return Ok(()),
        Err(message) => {
            eprintln!("lwrap: {message}");
            return Err(2);
        }
    };

    let input = match read_input(&config.source) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("lwrap: cannot read {}: {err}", config.source);
            return Err(1);
        }
    };

    let report = wrap_text(&input, &config.opts);
    print!("{}", report.text);

    if config.stats {
        eprintln!("lines: {}", report.lines);
        eprintln!("words: {}", report.index.total());
        eprintln!("longest: {}", report.index.longest());
        eprintln!("length count");
        for (len, count) in report.index.histogram() {
            eprintln!("{len:>3} {count:>4}");
        }
    }
    Ok(())
}

fn parse_args(args: &[String]) -> Result<Option<Config>, String> {
    let mut source: Option<String> = None;
    let mut width = 72usize;
    let mut break_long_words = true;
    let mut stats = false;
    let mut i = 0;

    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => {
                print_usage();
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("lwrap {VERSION}");
                return Ok(None);
            }
            "-w" | "--width" => {
                i += 1;
                let value = args.get(i).ok_or("--width needs a number")?;
                width = parse_width(value)?;
            }
            "--no-break-words" => break_long_words = false,
            "--stats" => stats = true,
            other if other.starts_with("--width=") => {
                width = parse_width(&other["--width=".len()..])?;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option {other}"));
            }
            other => {
                if source.is_some() {
                    return Err("only one input file is supported".to_string());
                }
                source = Some(other.to_string());
            }
        }
        i += 1;
    }

    let source = source.ok_or("missing input file, try --help")?;
    Ok(Some(Config {
        source,
        opts: WrapOptions { width, break_long_words },
        stats,
    }))
}

fn parse_width(value: &str) -> Result<usize, String> {
    match value.parse::<usize>() {
        Ok(0) => Err("width must be at least 1".to_string()),
        Ok(width) => Ok(width),
        Err(_) => Err(format!("not a width: {value}")),
    }
}

fn read_input(source: &str) -> io::Result<String> {
    if source == "-" {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        Ok(buffer)
    } else {
        fs::read_to_string(source)
    }
}

fn print_usage() {
    println!("lwrap {VERSION}");
    println!("wrap fixed width text without breaking words");
    println!();
    println!("usage: lwrap <file|-> [options]");
    println!();
    println!("options:");
    println!("  -w, --width <n>    target line width (default 72)");
    println!("      --no-break-words  let over-long words overflow the width");
    println!("      --stats        word length histogram on stderr");
    println!("  -h, --help         show this message");
    println!("  -V, --version      print the version");
}
