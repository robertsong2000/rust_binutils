use rust_binutils::util::read_file;
use rust_binutils::{cli, elf, macho};

fn main() {
    if let Err(err) = run() {
        eprintln!("rust-size: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::args();
    let files = cli::require_files(&args, "rust-size FILE...")?;
    println!(
        "{:>10} {:>10} {:>10} {:>10} {}",
        "text", "data", "bss", "dec", "filename"
    );
    for file in files {
        let data = read_file(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        let (text, data_size, bss) = object_size(&data)?;
        println!(
            "{:>10} {:>10} {:>10} {:>10} {}",
            text,
            data_size,
            bss,
            text + data_size + bss,
            file.display()
        );
    }
    Ok(())
}

fn object_size(data: &[u8]) -> Result<(u64, u64, u64), String> {
    let fat = macho::fat_slices(data);
    if let Some((_, slice)) = fat.first() {
        return object_size(slice);
    }
    if macho::is_macho(data) {
        let object = macho::parse(data)?;
        let mut text = 0;
        let mut data_size = 0;
        let mut bss = 0;
        for section in object.sections {
            match section.name.as_str() {
                "__text" => text += section.size,
                "__data" => data_size += section.size,
                "__bss" => bss += section.size,
                _ => {}
            }
        }
        return Ok((text, data_size, bss));
    }
    if elf::is_elf(data) {
        let object = elf::parse(data)?;
        let mut text = 0;
        let mut data_size = 0;
        let mut bss = 0;
        for section in object.sections {
            if section.name == ".text" {
                text += section.size;
            } else if section.name == ".data" || section.name == ".rodata" {
                data_size += section.size;
            } else if section.name == ".bss" {
                bss += section.size;
            }
        }
        return Ok((text, data_size, bss));
    }
    Err("unsupported object format".to_string())
}
