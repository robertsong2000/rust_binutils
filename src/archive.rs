use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

const ARMAG: &[u8] = b"!<arch>\n";

#[derive(Debug, Clone)]
pub struct Member<'a> {
    pub name: String,
    pub mtime: String,
    pub uid: String,
    pub gid: String,
    pub mode: String,
    pub size: usize,
    pub data: &'a [u8],
}

pub fn is_archive(data: &[u8]) -> bool {
    data.starts_with(ARMAG)
}

pub fn parse(data: &[u8]) -> Result<Vec<Member<'_>>, String> {
    if !is_archive(data) {
        return Err("not an archive".to_string());
    }
    let mut members = Vec::new();
    let mut off = ARMAG.len();
    while off + 60 <= data.len() {
        let hdr = &data[off..off + 60];
        if &hdr[58..60] != b"`\n" {
            return Err("invalid archive member header".to_string());
        }
        let raw_name = field(hdr, 0, 16);
        let mtime = field(hdr, 16, 12);
        let uid = field(hdr, 28, 6);
        let gid = field(hdr, 34, 6);
        let mode = field(hdr, 40, 8);
        let size: usize = field(hdr, 48, 10).parse().unwrap_or(0);
        off += 60;
        if off + size > data.len() {
            return Err("truncated archive member".to_string());
        }
        let (name, data_start, payload_size) = if raw_name == "#1/" {
            return Err("unsupported archive member name".to_string());
        } else if let Some(rest) = raw_name.strip_prefix("#1/") {
            let name_len: usize = rest.trim().parse().unwrap_or(0);
            let name_bytes = data.get(off..off + name_len).unwrap_or(&[]);
            (
                String::from_utf8_lossy(name_bytes)
                    .trim_end_matches('\0')
                    .to_string(),
                off + name_len,
                size.saturating_sub(name_len),
            )
        } else {
            (raw_name.trim_end_matches('/').to_string(), off, size)
        };
        let member_data = data
            .get(data_start..data_start + payload_size)
            .ok_or("invalid archive member data")?;
        members.push(Member {
            name,
            mtime,
            uid,
            gid,
            mode,
            size: payload_size,
            data: member_data,
        });
        off += size;
        if off % 2 == 1 {
            off += 1;
        }
    }
    Ok(members)
}

pub fn write_archive(path: &Path, members: &[(String, Vec<u8>)]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(ARMAG)?;
    for (name, bytes) in members {
        let normalized = if name.len() <= 15 && !name.contains(' ') {
            format!("{name}/")
        } else {
            format!("#1/{}", name.len())
        };
        let size = if normalized.starts_with("#1/") {
            bytes.len() + name.len()
        } else {
            bytes.len()
        };
        write!(
            file,
            "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
            normalized, 0, 0, 0, "100644", size
        )?;
        if normalized.starts_with("#1/") {
            file.write_all(name.as_bytes())?;
        }
        file.write_all(bytes)?;
        if size % 2 == 1 {
            file.write_all(b"\n")?;
        }
    }
    Ok(())
}

fn field(data: &[u8], off: usize, len: usize) -> String {
    String::from_utf8_lossy(&data[off..off + len])
        .trim()
        .to_string()
}
