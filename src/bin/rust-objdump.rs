use rust_binutils::util::{hex_dump, read_file};
use rust_binutils::{cli, elf, macho};

fn main() {
    if let Err(err) = run() {
        eprintln!("rust-objdump: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::args();
    let show_headers = cli::has_flag(&args, "-h", "--headers");
    let dump_all = cli::has_flag(&args, "-s", "--full-contents");
    let files = cli::require_files(&args, "rust-objdump [-h] [-s] FILE...")?;
    for file in files {
        let data = read_file(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        println!("\n{}: file format {}", file.display(), format_name(&data));
        if show_headers || !dump_all {
            print_headers(&data)?;
        }
        if dump_all {
            hex_dump(&data, 0);
        }
    }
    Ok(())
}

fn format_name(data: &[u8]) -> &'static str {
    if macho::is_macho(data) {
        "mach-o"
    } else if !macho::fat_slices(data).is_empty() {
        "mach-o-fat"
    } else if elf::is_elf(data) {
        "elf"
    } else {
        "binary"
    }
}

fn print_headers(data: &[u8]) -> Result<(), String> {
    let fat = macho::fat_slices(data);
    if let Some((arch, slice)) = fat.first() {
        println!("architecture: {arch}");
        return print_headers(slice);
    }
    if macho::is_macho(data) {
        let object = macho::parse(data)?;
        println!(
            "architecture: {}  bits: {}  commands: {}",
            macho::cpu_name(object.header.cpu_type),
            if object.header.is_64 { 64 } else { 32 },
            object.header.ncmds
        );
        println!(
            "{:<4} {:<18} {:<18} {:>10} {:>10}",
            "idx", "segment", "section", "size", "offset"
        );
        for (idx, section) in object.sections.iter().enumerate() {
            println!(
                "{:<4} {:<18} {:<18} {:>10x} {:>10x}",
                idx, section.segment, section.name, section.size, section.offset
            );
        }
        return Ok(());
    }
    if elf::is_elf(data) {
        let object = elf::parse(data)?;
        println!(
            "architecture: {}  class: ELF{}  entry: 0x{:x}",
            elf::machine_name(object.header.machine),
            if object.header.class == 2 { 64 } else { 32 },
            object.header.entry
        );
        println!(
            "{:<4} {:<20} {:>10} {:>10} {:>10}",
            "idx", "section", "addr", "size", "offset"
        );
        for (idx, section) in object.sections.iter().enumerate() {
            println!(
                "{:<4} {:<20} {:>10x} {:>10x} {:>10x}",
                idx, section.name, section.address, section.size, section.offset
            );
        }
        return Ok(());
    }
    Ok(())
}
