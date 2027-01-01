//! Reuse the LZW payload and replace just the single-image prefix when
//! ImageWriter receives a reader's detached GIF metadata.
use super::*;

pub(in crate::runtime_cli::archive::image_io) struct Output {
    pub(super) stream: Option<Arc<Header>>,
    pub(super) image: Option<Arc<Header>>,
}

fn blocks(out: &mut Vec<u8>, bytes: &[u8]) {
    for part in bytes.chunks(255) {
        out.push(part.len() as u8);
        out.extend_from_slice(part);
    }
    out.push(0);
}

fn size_bits(palette: &[u8]) -> Option<u8> {
    let entries = palette.len() / 3;
    if !(2..=256).contains(&entries) || !entries.is_power_of_two() || entries * 3 != palette.len() {
        return None;
    }
    Some(entries.ilog2() as u8 - 1)
}

impl Output {
    pub(in crate::runtime_cli::archive::image_io) fn apply(
        &self,
        bytes: &mut Vec<u8>,
        gray: bool,
    ) -> Option<()> {
        // Only consume a frame produced by gif_codec::encode_frame.
        let end = gif_codec::header_end(bytes)?;
        let generated = bytes.get(13..end)?;
        let mut offset = end;
        let mut control = [0u8; 4];
        let transparent = bytes.get(end..end + 3)? == [0x21, 0xf9, 4];
        if transparent {
            control.copy_from_slice(bytes.get(end + 3..end + 7)?);
            offset += 8;
        }
        let mut descriptor: [u8; 10] = bytes.get(offset..offset + 10)?.try_into().ok()?;
        if descriptor[0] != 0x2c || generated.is_empty() {
            return None;
        }
        let stream = self.stream.as_deref();
        let image = self.image.as_deref();
        let local = image
            .map(|m| m.palette.as_slice())
            .filter(|p| !p.is_empty())
            .unwrap_or(generated);
        let global = stream
            .map(|m| m.palette.as_slice())
            .filter(|p| !p.is_empty())
            .unwrap_or(if image.is_some() { &[] } else { generated });
        let mut prefix = bytes.get(..13)?.to_vec();
        if let Some(m) = stream {
            let version: &[u8; 3] = m.version.as_bytes().try_into().ok()?;
            prefix[3..6].copy_from_slice(version);
            prefix[6..13].copy_from_slice(&m.descriptor[..7]);
            for (dst, src) in prefix[6..10]
                .chunks_exact_mut(2)
                .zip(descriptor[5..9].chunks_exact(2))
            {
                if dst == [0, 0] {
                    dst.copy_from_slice(src);
                }
            }
        } else {
            prefix[10] = 0x70;
        }
        prefix[10] &= 0x78;
        if global.is_empty() {
            prefix[10] |= size_bits(local)?;
        } else {
            prefix[10] |= 0x80 | size_bits(global)?;
            prefix.extend_from_slice(global);
        }
        if let Some(m) = image {
            descriptor[1..5].copy_from_slice(&m.descriptor[..4]);
            if !m.palette.is_empty() || gray {
                control = m.control;
            } else {
                control[0] |= m.control[0] & !1;
                control[1..3].copy_from_slice(&m.control[1..3]);
                if !transparent {
                    control[3] = m.control[3];
                }
            }
        }
        if image.is_some() || transparent {
            control[0] &= 15;
            prefix.extend_from_slice(&[0x21, 0xf9, 4]);
            prefix.extend_from_slice(&control);
            prefix.push(0);
        }
        if let Some(m) = image {
            if let Some((header, value)) = &m.text {
                prefix.extend_from_slice(&[0x21, 1, 12]);
                prefix.extend_from_slice(header);
                blocks(&mut prefix, value);
            }
            for (id, payload) in &m.apps {
                prefix.extend_from_slice(&[0x21, 255, 11]);
                prefix.extend_from_slice(id);
                blocks(&mut prefix, payload);
            }
            for comment in &m.comments {
                prefix.extend_from_slice(&[0x21, 254]);
                blocks(&mut prefix, comment);
            }
        }
        descriptor[9] &= 0x40;
        descriptor[9] |= size_bits(local)?;
        if local != global {
            descriptor[9] |= 0x80;
            // GIF89a §20: only the original local palette carries its sort flag.
            if let Some(m) = image.filter(|m| !m.palette.is_empty()) {
                descriptor[9] |= m.descriptor[8] & 0x20;
            }
        }
        prefix.extend_from_slice(&descriptor);
        if local != global {
            prefix.extend_from_slice(local);
        }
        bytes.splice(..offset + 10, prefix);
        Some(())
    }
}
