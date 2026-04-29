use std::fs;
use std::path::{Path, PathBuf};

use rust_binutils::archive;
use rust_binutils::cli;
use rust_binutils::util::read_file;

fn main() {
    if let Err(err) = run() {
        eprintln!("rust-ar: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::args();
    if args.len() < 2 {
        return Err("usage: rust-ar [t|x|r|c] ARCHIVE [FILE...]".to_string());
    }
    let op = args[0].chars().next().unwrap_or(' ');
    let archive_path = PathBuf::from(&args[1]);
    let files: Vec<PathBuf> = args.iter().skip(2).map(PathBuf::from).collect();
    match op {
        't' => list(&archive_path),
        'x' => extract(&archive_path, &files),
        'r' | 'c' => replace(&archive_path, &files, op == 'c'),
        _ => Err("usage: rust-ar [t|x|r|c] ARCHIVE [FILE...]".to_string()),
    }
}

fn list(path: &Path) -> Result<(), String> {
    let data = read_file(path).map_err(|err| format!("{}: {err}", path.display()))?;
    for member in archive::parse(&data)? {
        println!("{}", member.name);
    }
    Ok(())
}

fn extract(path: &Path, selected: &[PathBuf]) -> Result<(), String> {
    let data = read_file(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let selected_names: Vec<String> = selected
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    for member in archive::parse(&data)? {
        if !selected_names.is_empty() && !selected_names.iter().any(|name| name == &member.name) {
            continue;
        }
        fs::write(&member.name, member.data).map_err(|err| format!("{}: {err}", member.name))?;
    }
    Ok(())
}

fn replace(path: &Path, files: &[PathBuf], create: bool) -> Result<(), String> {
    if files.is_empty() {
        return Err("rust-ar: no input files".to_string());
    }
    if !create && !path.exists() {
        return Err(format!("{}: archive does not exist", path.display()));
    }

    let mut members: Vec<(String, Vec<u8>)> = Vec::new();
    if path.exists() && !create {
        let data = read_file(path).map_err(|err| format!("{}: {err}", path.display()))?;
        for member in archive::parse(&data)? {
            if !files.iter().any(|file| file_name(file) == member.name) {
                members.push((member.name, member.data.to_vec()));
            }
        }
    }

    for file in files {
        let bytes = read_file(file).map_err(|err| format!("{}: {err}", file.display()))?;
        members.push((file_name(file), bytes));
    }
    archive::write_archive(path, &members).map_err(|err| format!("{}: {err}", path.display()))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}
