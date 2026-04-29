use rust_binutils::util::read_file;
use rust_binutils::{cli, elf, macho};

fn main() {
    if let Err(err) = run() {
        eprintln!("rust-nm: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = cli::args();
    let files = cli::require_files(&args, "rust-nm FILE...")?;
    let multi = files.len() > 1;
    for file in files {
        let data = read_file(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        if multi {
            println!("\n{}:", file.display());
        }
        print_symbols(&data)?;
    }
    Ok(())
}

fn print_symbols(data: &[u8]) -> Result<(), String> {
    let fat = macho::fat_slices(data);
    if let Some((arch, slice)) = fat.first() {
        println!("{}:", arch);
        return print_symbols(slice);
    }
    if macho::is_macho(data) {
        let object = macho::parse(data)?;
        for symbol in object.symbols {
            if symbol.kind == 'U' {
                println!("{:>16} {} {}", "", symbol.kind, symbol.name);
            } else {
                println!("{:016x} {} {}", symbol.value, symbol.kind, symbol.name);
            }
        }
        return Ok(());
    }
    if elf::is_elf(data) {
        let object = elf::parse(data)?;
        for symbol in object.symbols {
            if symbol.name.is_empty() {
                continue;
            }
            let kind = elf_symbol_kind(symbol.info, symbol.shndx, &object.sections);
            if kind == 'U' {
                println!("{:>16} {} {}", "", kind, symbol.name);
            } else {
                println!("{:016x} {} {}", symbol.value, kind, symbol.name);
            }
        }
        return Ok(());
    }
    Err("unsupported object format".to_string())
}

fn elf_symbol_kind(info: u8, shndx: u16, sections: &[elf::Section]) -> char {
    const SHN_UNDEF: u16 = 0;
    const STB_GLOBAL: u8 = 1;
    let bind = info >> 4;
    if shndx == SHN_UNDEF {
        return 'U';
    }
    let upper = bind == STB_GLOBAL;
    let name = sections
        .get(shndx as usize)
        .map(|section| section.name.as_str())
        .unwrap_or("");
    let kind = match name {
        ".text" => 't',
        ".data" | ".rodata" => 'd',
        ".bss" => 'b',
        _ => 's',
    };
    if upper {
        kind.to_ascii_uppercase()
    } else {
        kind
    }
}
