//! Merge application-provided GIF metadata in document order. A bad node
//! stops the merge, retaining completed fields, never a partial color table.
use super::*;
mod stream;
use crate::runtime_cli::archive::{integer_parse, locale, object};
use unjw_host_wasmtime::GuestBytes;

const NEXT: i32 = 0;
const CHILDREN: i32 = 1;
const DONE_SECTION: i32 = 2;

#[derive(Default)]
struct Merge {
    native: bool,
    release: i32,
    frame: Header,
    section: String,
    palette: Option<Palette>,
}

struct Palette {
    depth: i32,
    expected: Option<usize>,
    sorted: bool,
    rgb: Vec<u8>,
}

struct Attrs {
    fields: Vec<String>,
    release: i32,
}

impl Attrs {
    fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .chunks_exact(2)
            .find(|pair| pair[0] == key)
            .map(|pair| pair[1].as_str())
    }
    fn flag(&self, key: &str) -> Option<bool> {
        match self.get(key)? {
            "TRUE" | "true" => Some(true),
            "FALSE" | "false" => Some(false),
            _ => None,
        }
    }
    fn number(&self, key: &str, min: i32, max: i32) -> Option<i32> {
        let text = self.get(key)?;
        if text.is_empty() {
            return Some(-1);
        }
        let n = if text.is_ascii() {
            text.parse().ok()?
        } else {
            integer_parse::parse(
                &text.encode_utf16().collect::<Vec<_>>(),
                10,
                self.release,
                false,
            )? as i32
        };
        (min..=max).contains(&n).then_some(n)
    }
    fn word(&self, key: &str, min: i32) -> Option<[u8; 2]> {
        Some((self.number(key, min, 65535)? as u16).to_le_bytes())
    }
    fn byte(&self, key: &str, min: i32) -> Option<u8> {
        Some(self.number(key, min, 255)? as u8)
    }
}

fn latin1(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| u8::try_from(c as u32).unwrap_or(b'?'))
        .collect()
}

impl Merge {
    fn finish_palette(&mut self) -> Option<()> {
        if let Some(p) = self.palette.take() {
            let size = p.rgb.len() / 3;
            // A standard Palette has no declared length. OpenJDK accepts it
            // during merge, then rejects unencodable sizes at write time.
            if size == 0 || p.expected.is_some_and(|n| n != size) {
                return None;
            }
            self.frame.palette = p.rgb;
            let (slot, bit) = if self.frame.stream { (4, 8) } else { (8, 32) };
            let flags = &mut self.frame.descriptor[slot];
            *flags = (*flags & !bit) | if p.sorted { bit } else { 0 };
        }
        Some(())
    }

    fn visit(&mut self, depth: i32, tag: String, a: Attrs, data: Option<Arc<[u8]>>) -> Option<i32> {
        if self.palette.as_ref().is_some_and(|p| p.depth != depth) {
            self.finish_palette()?;
        }
        if let Some(p) = &mut self.palette {
            if tag
                != if self.native {
                    "ColorTableEntry"
                } else {
                    "PaletteEntry"
                }
            {
                return None;
            }
            let i = usize::try_from(a.number("index", 0, 255)?).ok()? * 3;
            let rgb = [a.byte("red", 0)?, a.byte("green", 0)?, a.byte("blue", 0)?];
            p.rgb.resize(p.rgb.len().max(i + 3), 0);
            p.rgb[i..i + 3].copy_from_slice(&rgb);
            return Some(NEXT);
        }
        if depth == 1 {
            self.section = tag;
            if self.frame.stream {
                return self.stream_node(&a);
            }
            if self.native {
                return self.native_node(&a);
            }
            return Some(match self.section.as_str() {
                "Chroma" | "Compression" | "Dimension" | "Text" | "Transparency" => CHILDREN,
                _ => NEXT,
            });
        }
        if self.frame.stream && (self.section != "Chroma" || tag != "Palette") {
            return self.stream_child(&tag, &a);
        }
        let f = &mut self.frame;
        match (self.native, self.section.as_str(), tag.as_str()) {
            (true, "CommentExtensions", "CommentExtension") => {
                f.comments.push(latin1(a.get("value")?))
            }
            (true, "ApplicationExtensions", "ApplicationExtension") => {
                let id = latin1(a.get("applicationID")?);
                let code = latin1(a.get("authenticationCode")?);
                let mut prefix = [0; 11];
                prefix[..8].copy_from_slice(id.get(..8)?);
                prefix[8..].copy_from_slice(code.get(..3)?);
                f.apps.push((prefix, data?));
                return Some(DONE_SECTION);
            }
            (true, _, _) => return None,
            (false, "Chroma", "Palette") => {
                self.palette = Some(Palette {
                    depth: 3,
                    expected: None,
                    sorted: false,
                    rgb: Vec::new(),
                });
                return Some(CHILDREN);
            }
            (false, "Compression", "NumProgressiveScans") => {
                let scans = match a.get("value") {
                    None | Some("") => 4,
                    _ => a.number("value", 1, i32::MAX)?,
                };
                if scans > 1 {
                    f.descriptor[8] |= 64;
                }
                return Some(DONE_SECTION);
            }
            (false, "Dimension", "HorizontalPixelOffset") => {
                f.descriptor[..2].copy_from_slice(&a.word("value", 0)?)
            }
            (false, "Dimension", "VerticalPixelOffset") => {
                f.descriptor[2..4].copy_from_slice(&a.word("value", 0)?)
            }
            (false, "Transparency", "TransparentIndex") => {
                f.control[3] = a.byte("value", 0)?;
                f.control[0] |= 1;
                return Some(DONE_SECTION);
            }
            (false, "Text", "TextEntry") => {
                if a.get("compression").unwrap_or("none") == "none"
                    && encoding_rs::java::charsets::registry(self.release as u16)
                        .index(a.get("encoding").unwrap_or("ISO-8859-1"))
                        .is_some()
                {
                    f.comments.push(latin1(a.get("value")?));
                }
            }
            _ => {}
        }
        Some(NEXT)
    }

    fn native_node(&mut self, a: &Attrs) -> Option<i32> {
        let f = &mut self.frame;
        match self.section.as_str() {
            "ImageDescriptor" => {
                f.descriptor[..2].copy_from_slice(&a.word("imageLeftPosition", 0)?);
                f.descriptor[2..4].copy_from_slice(&a.word("imageTopPosition", 0)?);
                // The writer supplies actual dimensions after the merge.
                a.word("imageWidth", 1)?;
                a.word("imageHeight", 1)?;
                f.descriptor[8] =
                    (f.descriptor[8] & !64) | (u8::from(a.flag("interlaceFlag")?) << 6);
            }
            "LocalColorTable" => {
                let size = usize::try_from(a.number("sizeOfLocalColorTable", 2, 256)?).ok()?;
                if !size.is_power_of_two() {
                    return None;
                }
                self.palette = Some(Palette {
                    depth: 2,
                    expected: Some(size),
                    sorted: a.flag("sortFlag")?,
                    rgb: Vec::with_capacity(size * 3),
                });
                return Some(CHILDREN);
            }
            "GraphicControlExtension" => {
                let method = a.get("disposalMethod")?;
                let n = DISPOSAL.iter().position(|&s| s == method)? as u8;
                f.control[0] = (n << 2) | (f.control[0] & 3);
                f.control[0] = (f.control[0] & !2) | (u8::from(a.flag("userInputFlag")?) << 1);
                f.control[0] = (f.control[0] & !1) | u8::from(a.flag("transparentColorFlag")?);
                f.control[1..3].copy_from_slice(&a.word("delayTime", 0)?);
                f.control[3] = a.number("transparentColorIndex", 0, 65535)? as u8;
            }
            "PlainTextExtension" => {
                let mut header = [0; 12];
                for (chunk, (key, min)) in header[..8].chunks_exact_mut(2).zip([
                    ("textGridLeft", 0),
                    ("textGridTop", 0),
                    ("textGridWidth", 1),
                    ("textGridHeight", 1),
                ]) {
                    chunk.copy_from_slice(&a.word(key, min)?);
                }
                header[8] = a.byte("characterCellWidth", 1)?;
                header[9] = a.byte("characterCellHeight", 1)?;
                header[10] = a.byte("textForegroundColor", 0)?;
                header[11] = a.byte("textBackgroundColor", 0)?;
                f.text = Some((header, latin1(a.get("text").unwrap_or(""))));
            }
            "CommentExtensions" | "ApplicationExtensions" => return Some(CHILDREN),
            _ => return None,
        }
        Some(NEXT)
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageGifStart.name(),
        |mut c: Caller<'_, T>, flags: i32, release: i32| {
            let mut frame = Header::default();
            if flags & 2 != 0 {
                frame.stream = true;
                frame.version = "89a".into();
                frame.descriptor[4] = 0x70;
            }
            ExternRef::new(
                &mut c,
                Merge {
                    native: flags & 1 != 0,
                    frame,
                    release: match release {
                        8 | 11 | 17 | 21 | 25 => release,
                        _ => 25,
                    },
                    ..Merge::default()
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageGifMerge.name(),
        |mut c: Caller<'_, T>,
         handle: Rooted<ExternRef>,
         depth: i32,
         attrs: GuestArray,
         payload: Option<GuestArray>|
         -> Result<i32> {
            let mut fields = object::rooted_elems(&attrs, &mut c)?.into_iter();
            let mut read = |v: Val| -> Result<String> {
                if v.anyref().flatten().is_none() {
                    return Ok(String::new());
                }
                Ok(String::from_utf16_lossy(&locale::read_string(&mut c, v)?))
            };
            let Some(name) = fields.next() else {
                return Ok(-1);
            };
            let name = read(name)?;
            let fields = fields.map(read).collect::<Result<Vec<_>>>()?;
            let data = if let Some(array) = payload {
                let src = GuestBytes::new(&c, &array, 0, array.len(&c)? as i32)?;
                Some(src.with_range(&mut c, 0, src.len(), |v| Arc::<[u8]>::from(v))?)
            } else {
                None
            };
            let m = handle
                .data_mut(&mut c)?
                .and_then(|v| v.downcast_mut::<Merge>())
                .context("GIF merge state")?;
            let action = m.visit(
                depth,
                name,
                Attrs {
                    fields,
                    release: m.release,
                },
                data,
            );
            if action.is_none() {
                m.palette = None;
            }
            Ok(action.unwrap_or(-1))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageGifFinish.name(),
        |mut c: Caller<'_, T>, handle: Option<Rooted<ExternRef>>| -> Result<_> {
            let frame = if let Some(handle) = handle {
                let m = handle
                    .data_mut(&mut c)?
                    .and_then(|v| v.downcast_mut::<Merge>())
                    .context("GIF merge state")?;
                let _ = m.finish_palette();
                std::mem::take(&mut m.frame)
            } else {
                Header::default()
            };
            let size = frame.palette.len() / 3;
            let mode = if size != 0 && (size == 1 || !size.is_power_of_two()) {
                -(size as i32)
            } else {
                i32::from(frame.descriptor[8] & 64 != 0)
            };
            Ok((ExternRef::new(&mut c, Arc::new(frame))?, mode))
        },
    )?;
    Ok(())
}
