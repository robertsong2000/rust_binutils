use std::fs;
use std::io;
use std::path::Path;

pub fn read_file(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path)
}

pub fn read_u16(data: &[u8], off: usize, le: bool) -> Option<u16> {
    let bytes: [u8; 2] = data.get(off..off + 2)?.try_into().ok()?;
    Some(if le {
        u16::from_le_bytes(bytes)
    } else {
        u16::from_be_bytes(bytes)
    })
}

pub fn read_u32(data: &[u8], off: usize, le: bool) -> Option<u32> {
    let bytes: [u8; 4] = data.get(off..off + 4)?.try_into().ok()?;
    Some(if le {
        u32::from_le_bytes(bytes)
    } else {
        u32::from_be_bytes(bytes)
    })
}

pub fn read_u64(data: &[u8], off: usize, le: bool) -> Option<u64> {
    let bytes: [u8; 8] = data.get(off..off + 8)?.try_into().ok()?;
    Some(if le {
        u64::from_le_bytes(bytes)
    } else {
        u64::from_be_bytes(bytes)
    })
}

pub fn cstr(data: &[u8], off: usize) -> String {
    if off >= data.len() {
        return String::new();
    }
    let end = data[off..]
        .iter()
        .position(|b| *b == 0)
        .map(|pos| off + pos)
        .unwrap_or(data.len());
    String::from_utf8_lossy(&data[off..end]).into_owned()
}

pub fn printable(byte: u8) -> bool {
    byte == b'\t' || byte == b'\n' || byte == b'\r' || (0x20..=0x7e).contains(&byte)
}

pub fn hex_dump(data: &[u8], base: u64) {
    for (row, chunk) in data.chunks(16).enumerate() {
        print!("{:08x}  ", base + (row * 16) as u64);
        for idx in 0..16 {
            if let Some(byte) = chunk.get(idx) {
                print!("{byte:02x} ");
            } else {
                print!("   ");
            }
            if idx == 7 {
                print!(" ");
            }
        }
        print!(" |");
        for byte in chunk {
            let ch = if (0x20..=0x7e).contains(byte) {
                *byte as char
            } else {
                '.'
            };
            print!("{ch}");
        }
        println!("|");
    }
}
