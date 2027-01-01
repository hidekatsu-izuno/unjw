//! Stream metadata supplies a logical screen independently of image dimensions.
use super::*;
use crate::runtime_cli::archive::floating_parse;

fn size(a: &Attrs, key: &str) -> Option<[u8; 2]> {
    // Zero is reserved for a dimension to be filled after cropping/subsampling.
    Some((a.number(key, 1, 65535)?.max(0) as u16).to_le_bytes())
}

fn resolution(a: &Attrs, key: &str) -> Option<u8> {
    let bits = a.number(key, 1, 8)?;
    Some(if bits == -1 {
        0x70
    } else {
        ((bits - 1) as u8) << 4
    })
}

impl Merge {
    pub(super) fn stream_node(&mut self, a: &Attrs) -> Option<i32> {
        if !self.native {
            return Some(match self.section.as_str() {
                "Chroma" | "Dimension" | "Data" | "Document" => CHILDREN,
                _ => NEXT,
            });
        }
        let f = &mut self.frame;
        match self.section.as_str() {
            "Version" => {
                let version = a.get("value")?;
                if !matches!(version, "87a" | "89a") {
                    return None;
                }
                f.version = version.to_owned();
            }
            "LogicalScreenDescriptor" => {
                f.descriptor[..2].copy_from_slice(&size(a, "logicalScreenWidth")?);
                f.descriptor[2..4].copy_from_slice(&size(a, "logicalScreenHeight")?);
                f.descriptor[4] = (f.descriptor[4] & 8) | resolution(a, "colorResolution")?;
                f.descriptor[6] = a.number("pixelAspectRatio", 0, 255)?.max(0) as u8;
            }
            "GlobalColorTable" => {
                let size = usize::try_from(a.number("sizeOfGlobalColorTable", 2, 256)?).ok()?;
                if !size.is_power_of_two() {
                    return None;
                }
                f.descriptor[5] = a.number("backgroundColorIndex", 0, 255)?.max(0) as u8;
                self.palette = Some(Palette {
                    depth: 2,
                    expected: Some(size),
                    sorted: a.flag("sortFlag")?,
                    rgb: Vec::with_capacity(size * 3),
                });
                return Some(CHILDREN);
            }
            _ => return None,
        }
        Some(NEXT)
    }

    pub(super) fn stream_child(&mut self, tag: &str, a: &Attrs) -> Option<i32> {
        let f = &mut self.frame;
        match (self.section.as_str(), tag) {
            ("Chroma", "BackgroundIndex") => f.descriptor[5] = a.byte("value", 0)?,
            ("Data", "BitsPerSample") => {
                f.descriptor[4] = resolution(a, "value")?;
                return Some(DONE_SECTION);
            }
            ("Dimension", "HorizontalScreenSize") => {
                f.descriptor[..2].copy_from_slice(&size(a, "value")?)
            }
            ("Dimension", "VerticalScreenSize") => {
                f.descriptor[2..4].copy_from_slice(&size(a, "value")?)
            }
            ("Dimension", "PixelAspectRatio") => {
                let text = a.get("value")?.encode_utf16().collect::<Vec<_>>();
                let bits = floating_parse::parse_units(&text, false, self.release).ok()?;
                let ratio = f32::from_bits(bits as u32);
                f.descriptor[6] = if ratio == 1.0 {
                    0
                } else {
                    (ratio * 64.0 - 15.0) as u8
                };
            }
            ("Document", "FormatVersion") => {
                let version = a.get("value")?;
                if matches!(version, "87a" | "89a") {
                    f.version = version.to_owned();
                }
                return Some(DONE_SECTION);
            }
            _ => {}
        }
        Some(NEXT)
    }
}
