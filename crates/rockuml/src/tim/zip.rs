//! Reads files out of the ZIP archives `!import` names.

use std::io::Read;

use flate2::read::DeflateDecoder;

const END_OF_CENTRAL_DIRECTORY: &[u8] = b"PK\x05\x06";
const CENTRAL_FILE_HEADER: &[u8] = b"PK\x01\x02";
const LOCAL_FILE_HEADER_LENGTH: usize = 30;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;

/// The content of the file `name`; `None` when `archive` is no ZIP or has no such file.
pub(super) fn read_entry(archive: &[u8], name: &str) -> Option<Vec<u8>> {
    let end = archive
        .windows(END_OF_CENTRAL_DIRECTORY.len())
        .rposition(|window| window == END_OF_CENTRAL_DIRECTORY)?;
    let mut header = u32_at(archive, end + 16)?;
    for _ in 0..u16_at(archive, end + 10)? {
        if !archive.get(header..)?.starts_with(CENTRAL_FILE_HEADER) {
            return None;
        }
        let name_start = header + 46;
        let name_end = name_start + usize::from(u16_at(archive, header + 28)?);
        if archive.get(name_start..name_end)? == name.as_bytes() {
            return read_data(archive, header);
        }
        header = name_end
            + usize::from(u16_at(archive, header + 30)?)
            + usize::from(u16_at(archive, header + 32)?);
    }
    None
}

fn read_data(archive: &[u8], central_header: usize) -> Option<Vec<u8>> {
    let method = u16_at(archive, central_header + 10)?;
    let compressed_length = u32_at(archive, central_header + 20)?;
    let local_header = u32_at(archive, central_header + 42)?;
    let start = local_header
        + LOCAL_FILE_HEADER_LENGTH
        + usize::from(u16_at(archive, local_header + 26)?)
        + usize::from(u16_at(archive, local_header + 28)?);
    let data = archive.get(start..start.checked_add(compressed_length)?)?;
    match method {
        STORED => Some(data.to_vec()),
        DEFLATED => {
            let mut content = Vec::new();
            DeflateDecoder::new(data).read_to_end(&mut content).ok()?;
            Some(content)
        }
        _ => None,
    }
}

fn u16_at(bytes: &[u8], index: usize) -> Option<u16> {
    let bytes = bytes.get(index..index.checked_add(2)?)?;
    Some(u16::from_le_bytes(bytes.try_into().ok()?))
}

fn u32_at(bytes: &[u8], index: usize) -> Option<usize> {
    let bytes = bytes.get(index..index.checked_add(4)?)?;
    usize::try_from(u32::from_le_bytes(bytes.try_into().ok()?)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `a.iuml` holding `A -> B` as is, and `d/b.iuml` holding `bbbbbbbbbbbbbbbbbbbb` compressed.
    const ARCHIVE: &[u8] = include_bytes!("../../tests/data/import.zip");

    #[test]
    fn stored_and_deflated_files_are_read() {
        assert_eq!(read_entry(ARCHIVE, "a.iuml").unwrap(), b"A -> B");
        assert_eq!(read_entry(ARCHIVE, "d/b.iuml").unwrap(), [b'b'; 20]);
    }

    #[test]
    fn missing_files_and_broken_archives_have_no_content() {
        assert_eq!(read_entry(ARCHIVE, "c.iuml"), None);
        assert_eq!(read_entry(b"not a zip", "a.iuml"), None);
        assert_eq!(read_entry(&ARCHIVE[60..], "a.iuml"), None);
    }
}
