use rust_binutils::util::read_file;
use rust_binutils::{cli, elf};

fn main() {
    if let Err(err) = run() {
        eprintln!("rust-readelf: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::args();
    let show_symbols = cli::has_flag(&args, "-s", "--symbols");
    let files = cli::require_files(&args, "rust-readelf [-s] FILE...")?;
    for file in files {
        let data = read_file(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        let object = elf::parse(&data)?;
        println!("\nELF Header: {}", file.display());
        println!(
            "  Class: ELF{}",
            if object.header.class == 2 { 64 } else { 32 }
        );
        println!(
            "  Data: {} endian",
            if object.header.little_endian {
                "little"
            } else {
                "big"
            }
        );
        println!("  Type: {}", object.header.kind);
        println!("  Machine: {}", elf::machine_name(object.header.machine));
        println!("  Entry point: 0x{:x}", object.header.entry);
        println!("  Section header offset: {}", object.header.shoff);
        println!("  Section count: {}", object.header.shnum);
        println!("\nSection Headers:");
        println!(
            "{:<4} {:<20} {:>10} {:>10} {:>10}",
            "Nr", "Name", "Addr", "Off", "Size"
        );
        for (idx, section) in object.sections.iter().enumerate() {
            println!(
                "{:<4} {:<20} {:>10x} {:>10x} {:>10x}",
                idx, section.name, section.address, section.offset, section.size
            );
        }
        if show_symbols {
            println!("\nSymbol table:");
            println!(
                "{:<6} {:>16} {:>8} {:<6} Name",
                "Num", "Value", "Size", "Index"
            );
            for (idx, symbol) in object.symbols.iter().enumerate() {
                println!(
                    "{:<6} {:>16x} {:>8} {:<6} {}",
                    idx, symbol.value, symbol.size, symbol.shndx, symbol.name
                );
            }
        }
    }
    Ok(())
}
