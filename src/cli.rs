use std::env;
use std::path::PathBuf;

pub fn args() -> Vec<String> {
    env::args().skip(1).collect()
}

pub fn require_files(args: &[String], usage: &str) -> Result<Vec<PathBuf>, String> {
    let files: Vec<PathBuf> = args
        .iter()
        .filter(|arg| !arg.starts_with('-'))
        .map(PathBuf::from)
        .collect();
    if files.is_empty() {
        Err(format!("usage: {usage}"))
    } else {
        Ok(files)
    }
}

pub fn has_flag(args: &[String], short: &str, long: &str) -> bool {
    args.iter().any(|arg| arg == short || arg == long)
}
