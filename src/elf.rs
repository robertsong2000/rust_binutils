use crate::util::{cstr, read_u16, read_u32, read_u64};

#[derive(Debug, Clone)]
pub struct ElfHeader {
    pub class: u8,
    pub little_endian: bool,
    pub machine: u16,
    pub kind: u16,
    pub entry: u64,
    pub shoff: u64,
    pub shentsize: u16,
    pub shnum: u16,
    pub shstrndx: u16,
}

#[derive(Debug, Clone)]
pub struct Section {
    pub name: String,
    pub kind: u32,
    pub flags: u64,
    pub address: u64,
    pub offset: u64,
    pub size: u64,
    pub link: u32,
    pub entsize: u64,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub value: u64,
    pub size: u64,
    pub info: u8,
    pub shndx: u16,
}

#[derive(Debug, Clone)]
pub struct ElfObject {
    pub header: ElfHeader,
    pub sections: Vec<Section>,
    pub symbols: Vec<Symbol>,
}

pub fn is_elf(data: &[u8]) -> bool {
    data.starts_with(b"\x7fELF")
}

pub fn parse(data: &[u8]) -> Result<ElfObject, String> {
    if !is_elf(data) {
        return Err("not an ELF object".to_string());
    }
    let class = *data.get(4).ok_or("missing ELF class")?;
    let little_endian = match data.get(5).copied() {
        Some(1) => true,
        Some(2) => false,
        _ => return Err("unsupported ELF endianness".to_string()),
    };
    let header = if class == 2 {
        ElfHeader {
            class,
            little_endian,
            kind: read_u16(data, 16, little_endian).ok_or("missing e_type")?,
            machine: read_u16(data, 18, little_endian).ok_or("missing e_machine")?,
            entry: read_u64(data, 24, little_endian).ok_or("missing e_entry")?,
            shoff: read_u64(data, 40, little_endian).ok_or("missing e_shoff")?,
            shentsize: read_u16(data, 58, little_endian).ok_or("missing e_shentsize")?,
            shnum: read_u16(data, 60, little_endian).ok_or("missing e_shnum")?,
            shstrndx: read_u16(data, 62, little_endian).ok_or("missing e_shstrndx")?,
        }
    } else if class == 1 {
        ElfHeader {
            class,
            little_endian,
            kind: read_u16(data, 16, little_endian).ok_or("missing e_type")?,
            machine: read_u16(data, 18, little_endian).ok_or("missing e_machine")?,
            entry: read_u32(data, 24, little_endian).ok_or("missing e_entry")? as u64,
            shoff: read_u32(data, 32, little_endian).ok_or("missing e_shoff")? as u64,
            shentsize: read_u16(data, 46, little_endian).ok_or("missing e_shentsize")?,
            shnum: read_u16(data, 48, little_endian).ok_or("missing e_shnum")?,
            shstrndx: read_u16(data, 50, little_endian).ok_or("missing e_shstrndx")?,
        }
    } else {
        return Err("unsupported ELF class".to_string());
    };

    let raw_sections = parse_sections(data, &header)?;
    let shstr = raw_sections
        .get(header.shstrndx as usize)
        .and_then(|section| section_data(data, section))
        .unwrap_or(&[]);
    let sections: Vec<Section> = raw_sections
        .into_iter()
        .map(|mut section| {
            let name_off = section.name.parse::<usize>().unwrap_or(0);
            section.name = cstr(shstr, name_off);
            section
        })
        .collect();

    let mut symbols = Vec::new();
    for section in &sections {
        if section.kind != 2 && section.kind != 11 {
            continue;
        }
        let Some(symtab) = section_data(data, section) else {
            continue;
        };
        let Some(strtab_section) = sections.get(section.link as usize) else {
            continue;
        };
        let strtab = section_data(data, strtab_section).unwrap_or(&[]);
        let entsize = if section.entsize == 0 {
            if header.class == 2 {
                24
            } else {
                16
            }
        } else {
            section.entsize as usize
        };
        for off in (0..symtab.len()).step_by(entsize) {
            if off + entsize > symtab.len() {
                break;
            }
            let name_off = read_u32(symtab, off, header.little_endian).unwrap_or(0) as usize;
            let (info, shndx, value, size) = if header.class == 2 {
                (
                    symtab[off + 4],
                    read_u16(symtab, off + 6, header.little_endian).unwrap_or(0),
                    read_u64(symtab, off + 8, header.little_endian).unwrap_or(0),
                    read_u64(symtab, off + 16, header.little_endian).unwrap_or(0),
                )
            } else {
                (
                    symtab[off + 12],
                    read_u16(symtab, off + 14, header.little_endian).unwrap_or(0),
                    read_u32(symtab, off + 4, header.little_endian).unwrap_or(0) as u64,
                    read_u32(symtab, off + 8, header.little_endian).unwrap_or(0) as u64,
                )
            };
            symbols.push(Symbol {
                name: cstr(strtab, name_off),
                value,
                size,
                info,
                shndx,
            });
        }
    }

    Ok(ElfObject {
        header,
        sections,
        symbols,
    })
}

pub fn machine_name(machine: u16) -> &'static str {
    match machine {
        3 => "Intel 80386",
        62 => "AMD x86-64",
        183 => "AArch64",
        243 => "RISC-V",
        _ => "unknown",
    }
}

pub fn section_data<'a>(data: &'a [u8], section: &Section) -> Option<&'a [u8]> {
    let start = section.offset as usize;
    let end = start.checked_add(section.size as usize)?;
    data.get(start..end)
}

fn parse_sections(data: &[u8], header: &ElfHeader) -> Result<Vec<Section>, String> {
    let mut out = Vec::new();
    for idx in 0..header.shnum as usize {
        let off = header.shoff as usize + idx * header.shentsize as usize;
        if off + header.shentsize as usize > data.len() {
            break;
        }
        if header.class == 2 {
            out.push(Section {
                name: read_u32(data, off, header.little_endian)
                    .unwrap_or(0)
                    .to_string(),
                kind: read_u32(data, off + 4, header.little_endian).unwrap_or(0),
                flags: read_u64(data, off + 8, header.little_endian).unwrap_or(0),
                address: read_u64(data, off + 16, header.little_endian).unwrap_or(0),
                offset: read_u64(data, off + 24, header.little_endian).unwrap_or(0),
                size: read_u64(data, off + 32, header.little_endian).unwrap_or(0),
                link: read_u32(data, off + 40, header.little_endian).unwrap_or(0),
                entsize: read_u64(data, off + 56, header.little_endian).unwrap_or(0),
            });
        } else {
            out.push(Section {
                name: read_u32(data, off, header.little_endian)
                    .unwrap_or(0)
                    .to_string(),
                kind: read_u32(data, off + 4, header.little_endian).unwrap_or(0),
                flags: read_u32(data, off + 8, header.little_endian).unwrap_or(0) as u64,
                address: read_u32(data, off + 12, header.little_endian).unwrap_or(0) as u64,
                offset: read_u32(data, off + 16, header.little_endian).unwrap_or(0) as u64,
                size: read_u32(data, off + 20, header.little_endian).unwrap_or(0) as u64,
                link: read_u32(data, off + 24, header.little_endian).unwrap_or(0),
                entsize: read_u32(data, off + 36, header.little_endian).unwrap_or(0) as u64,
            });
        }
    }
    Ok(out)
}
