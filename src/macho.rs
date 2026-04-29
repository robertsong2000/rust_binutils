use crate::util::{cstr, read_u32, read_u64};

const MH_MAGIC: u32 = 0xfeedface;
const MH_MAGIC_64: u32 = 0xfeedfacf;
const MH_CIGAM: u32 = 0xcefaedfe;
const MH_CIGAM_64: u32 = 0xcffaedfe;
const FAT_MAGIC: u32 = 0xcafebabe;
const FAT_CIGAM: u32 = 0xbebafeca;
const LC_SEGMENT: u32 = 0x1;
const LC_SYMTAB: u32 = 0x2;
const LC_SEGMENT_64: u32 = 0x19;

#[derive(Debug, Clone)]
pub struct MachHeader {
    pub is_64: bool,
    pub little_endian: bool,
    pub cpu_type: u32,
    pub file_type: u32,
    pub ncmds: u32,
    pub sizeofcmds: u32,
}

#[derive(Debug, Clone)]
pub struct Section {
    pub name: String,
    pub segment: String,
    pub address: u64,
    pub size: u64,
    pub offset: u64,
    pub flags: u32,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub value: u64,
    pub kind: char,
}

#[derive(Debug, Clone)]
pub struct MachObject {
    pub header: MachHeader,
    pub sections: Vec<Section>,
    pub symbols: Vec<Symbol>,
}

pub fn is_macho(data: &[u8]) -> bool {
    let Some(magic) = read_u32(data, 0, true) else {
        return false;
    };
    matches!(magic, MH_MAGIC | MH_MAGIC_64 | MH_CIGAM | MH_CIGAM_64)
}

pub fn fat_slices(data: &[u8]) -> Vec<(String, &[u8])> {
    let Some(magic_be) = read_u32(data, 0, false) else {
        return Vec::new();
    };
    if magic_be != FAT_MAGIC && magic_be != FAT_CIGAM {
        return Vec::new();
    }
    let Some(nfat) = read_u32(data, 4, false) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for idx in 0..nfat as usize {
        let off = 8 + idx * 20;
        let Some(cpu) = read_u32(data, off, false) else {
            break;
        };
        let Some(offset) = read_u32(data, off + 8, false) else {
            break;
        };
        let Some(size) = read_u32(data, off + 12, false) else {
            break;
        };
        let start = offset as usize;
        let end = start.saturating_add(size as usize);
        if let Some(slice) = data.get(start..end) {
            out.push((cpu_name(cpu).to_string(), slice));
        }
    }
    out
}

pub fn parse(data: &[u8]) -> Result<MachObject, String> {
    let magic_le = read_u32(data, 0, true).ok_or("file is too small for Mach-O header")?;
    let (is_64, le) = match magic_le {
        MH_MAGIC => (false, true),
        MH_MAGIC_64 => (true, true),
        MH_CIGAM => (false, false),
        MH_CIGAM_64 => (true, false),
        _ => return Err("not a Mach-O object".to_string()),
    };

    let header_size = if is_64 { 32 } else { 28 };
    let header = MachHeader {
        is_64,
        little_endian: le,
        cpu_type: read_u32(data, 4, le).ok_or("missing cputype")?,
        file_type: read_u32(data, 12, le).ok_or("missing filetype")?,
        ncmds: read_u32(data, 16, le).ok_or("missing ncmds")?,
        sizeofcmds: read_u32(data, 20, le).ok_or("missing sizeofcmds")?,
    };

    let mut sections = Vec::new();
    let mut symoff = 0usize;
    let mut nsyms = 0usize;
    let mut stroff = 0usize;
    let mut strsize = 0usize;
    let mut cmd_off = header_size;

    for _ in 0..header.ncmds {
        let cmd = read_u32(data, cmd_off, le).ok_or("truncated load command")?;
        let cmdsize =
            read_u32(data, cmd_off + 4, le).ok_or("truncated load command size")? as usize;
        if cmdsize < 8 || cmd_off + cmdsize > data.len() {
            return Err("invalid Mach-O load command size".to_string());
        }
        match cmd {
            LC_SEGMENT_64 if is_64 => {
                let segname = fixed_name(data, cmd_off + 8, 16);
                let nsects = read_u32(data, cmd_off + 64, le).unwrap_or(0) as usize;
                let mut sect_off = cmd_off + 72;
                for _ in 0..nsects {
                    if sect_off + 80 > cmd_off + cmdsize {
                        break;
                    }
                    sections.push(Section {
                        name: fixed_name(data, sect_off, 16),
                        segment: fixed_name(data, sect_off + 16, 16).or_empty(segname.clone()),
                        address: read_u64(data, sect_off + 32, le).unwrap_or(0),
                        size: read_u64(data, sect_off + 40, le).unwrap_or(0),
                        offset: read_u32(data, sect_off + 48, le).unwrap_or(0) as u64,
                        flags: read_u32(data, sect_off + 64, le).unwrap_or(0),
                    });
                    sect_off += 80;
                }
            }
            LC_SEGMENT if !is_64 => {
                let segname = fixed_name(data, cmd_off + 8, 16);
                let nsects = read_u32(data, cmd_off + 48, le).unwrap_or(0) as usize;
                let mut sect_off = cmd_off + 56;
                for _ in 0..nsects {
                    if sect_off + 68 > cmd_off + cmdsize {
                        break;
                    }
                    sections.push(Section {
                        name: fixed_name(data, sect_off, 16),
                        segment: fixed_name(data, sect_off + 16, 16).or_empty(segname.clone()),
                        address: read_u32(data, sect_off + 32, le).unwrap_or(0) as u64,
                        size: read_u32(data, sect_off + 36, le).unwrap_or(0) as u64,
                        offset: read_u32(data, sect_off + 40, le).unwrap_or(0) as u64,
                        flags: read_u32(data, sect_off + 56, le).unwrap_or(0),
                    });
                    sect_off += 68;
                }
            }
            LC_SYMTAB => {
                symoff = read_u32(data, cmd_off + 8, le).unwrap_or(0) as usize;
                nsyms = read_u32(data, cmd_off + 12, le).unwrap_or(0) as usize;
                stroff = read_u32(data, cmd_off + 16, le).unwrap_or(0) as usize;
                strsize = read_u32(data, cmd_off + 20, le).unwrap_or(0) as usize;
            }
            _ => {}
        }
        cmd_off += cmdsize;
    }

    let mut symbols = Vec::new();
    let entry_size = if is_64 { 16 } else { 12 };
    let strtab = data
        .get(stroff..stroff.saturating_add(strsize))
        .unwrap_or(&[]);
    for idx in 0..nsyms {
        let off = symoff + idx * entry_size;
        if off + entry_size > data.len() {
            break;
        }
        let strx = read_u32(data, off, le).unwrap_or(0) as usize;
        let n_type = data[off + 4];
        let sect_index = data[off + 5] as usize;
        let value = if is_64 {
            read_u64(data, off + 8, le).unwrap_or(0)
        } else {
            read_u32(data, off + 8, le).unwrap_or(0) as u64
        };
        let mut name = cstr(strtab, strx);
        if name.is_empty() {
            name = "(anonymous)".to_string();
        }
        symbols.push(Symbol {
            name,
            value,
            kind: macho_symbol_kind(n_type, sect_index, &sections),
        });
    }

    Ok(MachObject {
        header,
        sections,
        symbols,
    })
}

pub fn cpu_name(cpu: u32) -> &'static str {
    match cpu {
        0x0100_0007 => "x86_64",
        0x0100_000c => "arm64",
        _ => match cpu & 0x00ff_ffff {
            7 => "i386",
            12 => "arm",
            18 => "powerpc",
            _ => "unknown",
        },
    }
}

fn macho_symbol_kind(n_type: u8, sect_index: usize, sections: &[Section]) -> char {
    match n_type & 0x0e {
        0x0 => 'U',
        0x2 => 'A',
        0xe => {
            let name = sections
                .get(sect_index.saturating_sub(1))
                .map(|section| section.name.as_str())
                .unwrap_or("");
            match name {
                "__text" => 'T',
                "__data" => 'D',
                "__bss" => 'B',
                _ => 'S',
            }
        }
        _ => '?',
    }
}

fn fixed_name(data: &[u8], off: usize, len: usize) -> String {
    let bytes = data.get(off..off + len).unwrap_or(&[]);
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

trait EmptyStringExt {
    fn or_empty(self, fallback: String) -> String;
}

impl EmptyStringExt for String {
    fn or_empty(self, fallback: String) -> String {
        if self.is_empty() {
            fallback
        } else {
            self
        }
    }
}
