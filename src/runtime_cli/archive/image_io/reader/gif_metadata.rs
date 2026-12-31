//! Detached GIF headers. Do not retain the compressed source or decode pixels.
use super::*;
mod output;
use crate::runtime_cli::archive::http::char_array;
pub(in crate::runtime_cli::archive::image_io) use output::Output;
use std::borrow::Cow;

#[derive(Default)]
struct Header {
    stream: bool,
    descriptor: [u8; 9],
    version: String,
    palette: Vec<u8>,
    control: [u8; 4],
    text: Option<([u8; 12], Vec<u8>)>,
    apps: Vec<([u8; 11], Arc<[u8]>)>,
    comments: Vec<Vec<u8>>,
}

fn latin(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

fn block<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let n = *input.split_off_first()? as usize;
    input.split_off(..n)
}

impl Header {
    fn parse(data: &[u8], offset: usize, stream: bool, ignore: bool) -> Option<Self> {
        let mut h = Self {
            stream,
            ..Self::default()
        };
        let end = gif_codec::header_end(data)?;
        if stream {
            h.version = latin(data.get(3..6)?);
            h.descriptor[..7].copy_from_slice(data.get(6..13)?);
            h.palette = data.get(13..end)?.to_vec();
            return Some(h);
        }
        let mut input = data.get(offset.max(end)..)?;
        loop {
            match *input.split_off_first()? {
                0x2c => {
                    h.descriptor = input.split_off(..9)?.try_into().ok()?;
                    h.palette = input
                        .get(..gif_codec::table_size(h.descriptor[8]))?
                        .to_vec();
                    return Some(h);
                }
                0x21 => (),
                _ => return None,
            }
            let label = *input.split_off_first()?;
            let keep = !ignore && matches!(label, 1 | 254 | 255);
            let first = if matches!(label, 1 | 249 | 255) {
                let head = block(&mut input)?;
                if label == 249 {
                    h.control = head.try_into().ok()?;
                }
                head
            } else {
                &[]
            };
            let mut body = Vec::new();
            loop {
                let part = block(&mut input)?;
                if part.is_empty() {
                    break;
                }
                if keep {
                    body.extend_from_slice(part);
                }
            }
            if keep {
                match label {
                    1 => h.text = Some((first.try_into().ok()?, body)),
                    254 => h.comments.push(body),
                    255 => {
                        let mut id = [0; 11];
                        let n = first.len().min(11);
                        id[..n].copy_from_slice(&first[..n]);
                        if first.len() > n {
                            body.splice(..0, first[n..].iter().copied());
                        }
                        h.apps.push((id, body.into()));
                    }
                    _ => (),
                }
            }
        }
    }
}

enum Step {
    Start(&'static str),
    Attribute(&'static str, Cow<'static, str>),
    Bytes(Arc<[u8]>),
    End,
}
#[derive(Default)]
struct Tree(Vec<Step>);
impl Tree {
    fn start(&mut self, tag: &'static str) {
        self.0.push(Step::Start(tag));
    }
    fn end(&mut self) {
        self.0.push(Step::End);
    }
    fn attr(&mut self, name: &'static str, value: impl Into<Cow<'static, str>>) {
        self.0.push(Step::Attribute(name, value.into()));
    }
    fn flag(&mut self, name: &'static str, flag: bool) {
        self.attr(name, if flag { "TRUE" } else { "FALSE" });
    }
    fn value(&mut self, tag: &'static str, value: impl Into<Cow<'static, str>>) {
        self.start(tag);
        self.attr("value", value);
        self.end();
    }
    fn words(&mut self, b: &[u8], names: &[&'static str]) {
        for (pair, name) in b.chunks_exact(2).zip(names) {
            self.attr(name, u16::from_le_bytes([pair[0], pair[1]]).to_string());
        }
    }
    fn palette(&mut self, palette: &[u8], tag: &'static str) {
        for (i, rgb) in palette.chunks_exact(3).enumerate() {
            self.start(tag);
            self.attr("index", i.to_string());
            for (key, value) in ["red", "green", "blue"].into_iter().zip(rgb) {
                self.attr(key, value.to_string());
            }
            self.end();
        }
        self.end();
    }
}

impl Header {
    fn native(&self, t: &mut Tree) {
        let d = self.descriptor;
        if self.stream {
            t.value("Version", self.version.clone());
            t.start("LogicalScreenDescriptor");
            t.words(&d, &["logicalScreenWidth", "logicalScreenHeight"]);
            t.attr("colorResolution", ((d[4] >> 4 & 7) + 1).to_string());
            t.attr("pixelAspectRatio", d[6].to_string());
            t.end();
            if !self.palette.is_empty() {
                t.start("GlobalColorTable");
                t.attr(
                    "sizeOfGlobalColorTable",
                    (self.palette.len() / 3).to_string(),
                );
                t.attr("backgroundColorIndex", d[5].to_string());
                t.flag("sortFlag", d[4] & 8 != 0);
                t.palette(&self.palette, "ColorTableEntry");
            }
            return;
        }
        t.start("ImageDescriptor");
        t.words(
            &d,
            &[
                "imageLeftPosition",
                "imageTopPosition",
                "imageWidth",
                "imageHeight",
            ],
        );
        t.flag("interlaceFlag", d[8] & 64 != 0);
        t.end();
        if !self.palette.is_empty() {
            t.start("LocalColorTable");
            t.attr(
                "sizeOfLocalColorTable",
                (self.palette.len() / 3).to_string(),
            );
            t.flag("sortFlag", d[8] & 32 != 0);
            t.palette(&self.palette, "ColorTableEntry");
        }
        let [flags, lo, hi, index] = self.control;
        let disposal = [
            "none",
            "doNotDispose",
            "restoreToBackgroundColor",
            "restoreToPrevious",
            "undefinedDisposalMethod4",
            "undefinedDisposalMethod5",
            "undefinedDisposalMethod6",
            "undefinedDisposalMethod7",
        ];
        t.start("GraphicControlExtension");
        t.attr("disposalMethod", disposal[usize::from(flags >> 2 & 7)]);
        t.flag("userInputFlag", flags & 2 != 0);
        t.flag("transparentColorFlag", flags & 1 != 0);
        t.attr("delayTime", u16::from_le_bytes([lo, hi]).to_string());
        t.attr("transparentColorIndex", index.to_string());
        t.end();
        if let Some((header, text)) = &self.text {
            t.start("PlainTextExtension");
            t.words(
                header,
                &[
                    "textGridLeft",
                    "textGridTop",
                    "textGridWidth",
                    "textGridHeight",
                ],
            );
            for (key, byte) in [
                "characterCellWidth",
                "characterCellHeight",
                "textForegroundColor",
                "textBackgroundColor",
            ]
            .into_iter()
            .zip(&header[8..])
            {
                t.attr(key, byte.to_string());
            }
            t.attr("text", latin(text));
            t.end();
        }
        if !self.apps.is_empty() {
            t.start("ApplicationExtensions");
            for (id, bytes) in &self.apps {
                t.start("ApplicationExtension");
                t.attr("applicationID", latin(&id[..8]));
                t.attr("authenticationCode", latin(&id[8..]));
                t.0.push(Step::Bytes(bytes.clone()));
                t.end();
            }
            t.end();
        }
        if !self.comments.is_empty() {
            t.start("CommentExtensions");
            for comment in &self.comments {
                t.value("CommentExtension", latin(comment));
            }
            t.end();
        }
    }
    fn standard(&self, t: &mut Tree) {
        let d = self.descriptor;
        let alpha = self.control[0] & 1 != 0;
        t.start("Chroma");
        t.start("ColorSpaceType");
        t.attr("name", "RGB");
        t.end();
        if !self.stream {
            t.value("NumChannels", if alpha { "4" } else { "3" });
        }
        t.value("BlackIsZero", "TRUE");
        if !self.palette.is_empty() {
            t.start("Palette");
            t.palette(&self.palette, "PaletteEntry");
            if self.stream {
                t.value("BackgroundIndex", d[5].to_string());
            }
        }
        t.end();
        t.start("Compression");
        t.value("CompressionTypeName", "lzw");
        t.value("Lossless", "TRUE");
        if !self.stream {
            t.value(
                "NumProgressiveScans",
                if d[8] & 64 != 0 { "4" } else { "1" },
            );
        }
        t.end();
        t.start("Data");
        t.value("SampleFormat", "Index");
        if self.stream {
            t.value("BitsPerSample", ((d[4] >> 4 & 7) + 1).to_string());
        }
        t.end();
        t.start("Dimension");
        if self.stream {
            let ratio = if d[6] == 0 {
                1.0
            } else {
                (f32::from(d[6]) + 15.0) / 64.0
            };
            t.value("PixelAspectRatio", format!("{ratio:?}"));
        }
        t.value("ImageOrientation", "Normal");
        let (horizontal, vertical) = if self.stream {
            ("HorizontalScreenSize", "VerticalScreenSize")
        } else {
            ("HorizontalPixelOffset", "VerticalPixelOffset")
        };
        t.value(horizontal, u16::from_le_bytes([d[0], d[1]]).to_string());
        t.value(vertical, u16::from_le_bytes([d[2], d[3]]).to_string());
        t.end();
        if self.stream {
            t.start("Document");
            t.value("FormatVersion", self.version.clone());
            t.end();
        }
        if !self.comments.is_empty() {
            t.start("Text");
            for comment in &self.comments {
                t.start("TextEntry");
                t.attr("value", latin(comment));
                t.attr("encoding", "ISO-8859-1");
                t.attr("compression", "none");
                t.end();
            }
            t.end();
        }
        if alpha {
            t.start("Transparency");
            t.value("TransparentIndex", self.control[3].to_string());
            t.end();
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ImageGifHeader.name(),
        |mut c: Caller<'_, T>, source: Rooted<ExternRef>, index: i32, ignore: i32| -> Result<_> {
            let src = source
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Arc<Source>>())
                .context("GIF input")?;
            if src.format != ImageFormat::Gif || index < -1 {
                return Ok((None, -3));
            }
            let offset = if index == -1 {
                0
            } else {
                match src.locate(index) {
                    Ok((offset, _, _)) => offset,
                    Err(code) => return Ok((None, code)),
                }
            };
            let Some(header) = Header::parse(&src.data, offset, index == -1, ignore != 0) else {
                return Ok((None, -1));
            };
            let interlaced = i32::from(header.descriptor[8] & 64 != 0);
            Ok((Some(ExternRef::new(&mut c, Arc::new(header))?), interlaced))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageGifOutput.name(),
        |mut c: Caller<'_, T>,
         stream: Option<Rooted<ExternRef>>,
         image: Option<Rooted<ExternRef>>|
         -> Result<_> {
            let header = |item: Rooted<ExternRef>| -> Result<_> {
                item.data(&c)?
                    .and_then(|v| v.downcast_ref::<Arc<Header>>())
                    .cloned()
                    .context("GIF header")
            };
            let output = Output {
                stream: stream.map(header).transpose()?,
                image: image.map(header).transpose()?,
            };
            Ok(ExternRef::new(&mut c, output)?)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageGifTree.name(),
        |mut c: Caller<'_, T>, source: Rooted<ExternRef>, standard: i32| -> Result<_> {
            let h = source
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Arc<Header>>())
                .context("GIF header")?;
            let mut tree = Tree::default();
            if standard != 0 {
                h.standard(&mut tree);
            } else {
                h.native(&mut tree);
            }
            let count = i32::try_from(tree.0.len())?;
            Ok((ExternRef::new(&mut c, tree)?, count))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ImageMetadataStep.name(),
        |mut c: Caller<'_, T>,
         source: Rooted<ExternRef>,
         index: i32,
         chars: GuestArray,
         bytes: GuestArray|
         -> Result<_> {
            let step = source
                .data(&c)?
                .and_then(|v| v.downcast_ref::<Tree>())
                .and_then(|t| t.0.get(index as usize))
                .context("metadata step")?;
            let (op, name, value) = match step {
                Step::Start(name) => (0, Some(*name), None),
                Step::Attribute(name, text) => (
                    1,
                    Some(*name),
                    Some(text.encode_utf16().collect::<Vec<_>>()),
                ),
                Step::Bytes(data) => {
                    let data = data.clone();
                    return Ok((2, Some(bytes_array(&mut c, &bytes, &data)?), None));
                }
                Step::End => (3, None, None),
            };
            let key = name
                .map(|s| char_array(&mut c, &chars, s.encode_utf16()))
                .transpose()?;
            let value = value.map(|v| char_array(&mut c, &chars, v)).transpose()?;
            Ok((op, key, value))
        },
    )?;
    Ok(())
}
