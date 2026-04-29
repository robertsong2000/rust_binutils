use std::path::Path;

use rust_binutils::cli;
use rust_binutils::util::{printable, read_file};

fn main() {
    if let Err(err) = run() {
        eprintln!("rust-strings: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::args();
    let min_len = parse_min_len(&args)?;
    let files = cli::require_files(&args, "rust-strings [-n LEN] FILE...")?;
    let show_name = files.len() > 1;
    for file in &files {
        let data = read_file(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        print_strings(&file, &data, min_len, show_name);
    }
    Ok(())
}

fn parse_min_len(args: &[String]) -> Result<usize, String> {
    let mut min_len = 4;
    let mut idx = 0;
    while idx < args.len() {
        if args[idx] == "-n" || args[idx] == "--bytes" {
            let value = args.get(idx + 1).ok_or("missing length after -n")?;
            min_len = value.parse().map_err(|_| "invalid -n length".to_string())?;
            idx += 2;
        } else {
            idx += 1;
        }
    }
    Ok(min_len)
}

fn print_strings(path: &Path, data: &[u8], min_len: usize, show_name: bool) {
    let mut start = None;
    for (idx, byte) in data.iter().copied().enumerate() {
        if printable(byte) && byte != b'\n' && byte != b'\r' {
            start.get_or_insert(idx);
            continue;
        }
        flush(path, data, start.take(), idx, min_len, show_name);
    }
    flush(path, data, start, data.len(), min_len, show_name);
}

fn flush(
    path: &Path,
    data: &[u8],
    start: Option<usize>,
    end: usize,
    min_len: usize,
    show_name: bool,
) {
    let Some(start) = start else {
        return;
    };
    if end.saturating_sub(start) < min_len {
        return;
    }
    if show_name {
        print!("{}: ", path.display());
    }
    println!("{}", String::from_utf8_lossy(&data[start..end]));
}
