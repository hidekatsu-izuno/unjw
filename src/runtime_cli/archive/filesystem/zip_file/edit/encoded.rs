//! The ZIP writer normally infers EFS from the byte sequence. Legacy names
//! may themselves be well-formed UTF-8. In that case clear EFS in both headers
//! of the single staged entry before copying it to the archive.
use super::*;
use std::{
    borrow::Cow,
    io::{Cursor, Write},
};
use zip::{ZipArchive,write::FullFileOptions};

pub(super) fn name(encoding: Encoding, text: &str) -> Result<Cow<'_, [u8]>> {
    let bytes = encoding
        .encode_strict(text)
        .context("unencodable ZIP name")?;
    wasmtime::ensure!(
        bytes.len() <= u16::MAX as usize && !bytes.contains(&0),
        "invalid ZIP name"
    );
    Ok(bytes)
}

pub(super) fn ambiguous(raw: &[u8], encoding: Encoding) -> bool {
    !matches!(encoding, Encoding::Utf8) && !raw.is_ascii() && std::str::from_utf8(raw).is_ok()
}

pub(super) fn clear_efs(bytes: &mut [u8]) -> Result<()> {
    clear_file_efs(&mut Cursor::new(bytes))
}

pub(super) fn clear_file_efs<T: Read + Seek + Write>(file: &mut T) -> Result<()> {
    let (local, central) = {
        file.rewind()?;
        let zip = ZipArchive::new(&mut *file)?;
        wasmtime::ensure!(zip.len() == 1, "expected one staged entry");
        let entry = zip.by_index_data(0)?;
        (entry.header_start(), entry.central_header_start())
    };
    for offset in [local + 7, central + 9] {
        let mut byte = [0];
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut byte)?;
        byte[0] &= !0x08;
        file.seek(SeekFrom::Start(offset))?;
        file.write_all(&byte)?;
    }
    Ok(())
}

// Directory entries are identified by their trailing slash. add_directory()
// only accepts UTF-8, so use the raw-name API for legacy names.
pub(super) fn write(
    writer: &mut ZipWriter<&mut File>,
    raw: &[u8],
    legacy: bool,
    options: FullFileOptions<'_, '_>,
    mut input: impl Read,
) -> Result<()> {
    if legacy && !raw.is_ascii() && std::str::from_utf8(raw).is_ok() {
        let mut stage = ZipWriter::new(Cursor::new(Vec::new()));
        stage.start_file_with_options(options.name(raw))?;
        io::copy(&mut input, &mut stage)?;
        let mut bytes = stage.finish()?.into_inner();
        clear_efs(&mut bytes)?;
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        writer.raw_copy_file(archive.by_index_raw(0)?)?;
    } else {
        writer.start_file_with_options(options.name(raw))?;
        io::copy(&mut input, writer)?;
    }
    Ok(())
}
