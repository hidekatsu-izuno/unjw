//! Indexed GIF input and single-frame output. Match the JDK palette builder's reverse scan,
//! binary transparency and incremental octree reduction before GIF LZW.
use super::*;
use gif::{Encoder, Frame};
use unjw::wasm::archive_runtime::image_storage::{GRAY_INDEXED, GRAY2, GRAY4};

const fn gray_table<const N: usize>() -> [u8; N] {
    let mut table = [0; N];
    let mut i = 0;
    while i < N {
        table[i] = ((i / 3) * 255 / (N / 3 - 1)) as u8;
        i += 1;
    }
    table
}

const FOUR_GRAYS: [u8; 12] = gray_table();
const SIXTEEN_GRAYS: [u8; 48] = gray_table();

pub(super) const PASSES: [(usize, usize); 4] = [(0, 8), (4, 8), (2, 4), (1, 2)];

// Keep one byte per pixel on the host. Feeding one full buffer to the LZW
// decoder avoids short reads at row boundaries in highly compressed images.
pub(super) struct Indexed {
    width: usize,
    height: usize,
    interlaced: bool,
    row_step: usize,
    kind: i32,
    // Only custom palettes and legacy expanded output need a lookup table.
    colors: Vec<i32>,
    indices: Vec<u8>,
}

pub(super) fn table_size(flags: u8) -> usize {
    if flags & 128 == 0 {
        0
    } else {
        6 << (flags & 7)
    }
}

pub(super) fn header_end(data: &[u8]) -> Option<usize> {
    Some(13 + table_size(*data.get(10)?))
}

// Keep global palette and the extensions belonging to this frame, without
// copying earlier frames or running their LZW decoders.
pub(super) fn frame(data: &[u8], offset: usize) -> Option<impl std::io::Read + '_> {
    use std::io::Read;
    let end = if offset == 0 { 0 } else { header_end(data)? };
    Some(data.get(..end)?.chain(data.get(offset..)?))
}

pub(super) fn frames(data: &[u8]) -> Option<Vec<usize>> {
    let mut pos = header_end(data)?;
    let mut start = pos;
    let mut offsets = Vec::new();
    loop {
        let marker = *data.get(pos)?;
        match marker {
            0x3b => return Some(offsets),
            0x21 => pos += 2,
            0x2c => {
                offsets.push(start);
                // Descriptor, local palette, minimum LZW code size.
                pos += 11 + table_size(*data.get(pos + 9)?);
            }
            _ => return None,
        }
        loop {
            let len = usize::from(*data.get(pos)?);
            pos += len + 1;
            if len == 0 {
                break;
            }
        }
        if marker == 0x2c {
            start = pos;
        }
    }
}

pub(super) fn dimensions(data: impl std::io::Read) -> Option<(i32, i32)> {
    let mut reader = gif::DecodeOptions::new().read_info(data).ok()?;
    let frame = reader.next_frame_info().ok()??;
    Some((frame.width.into(), frame.height.into()))
}

impl Indexed {
    pub(super) fn row_mask(&self, start: usize, step: usize) -> [i32; 8] {
        std::array::from_fn(|i| {
            if (start + i * (step % 8)) % self.row_step == 0 {
                255
            } else {
                0
            }
        })
    }

    pub(super) fn row(&self, y: usize) -> &[u8] {
        let row = if !self.interlaced {
            y
        } else {
            let mut offset = 0;
            for (start, step) in PASSES {
                if y >= start && (y - start) % step == 0 {
                    offset += (y - start) / step;
                    break;
                }
                offset += self.height.saturating_sub(start).div_ceil(step);
            }
            offset
        };
        &self.indices[row * self.width..(row + 1) * self.width]
    }

    pub(super) fn color(&self, index: u8) -> i32 {
        if matches!(self.kind, 5 | 6) {
            self.colors.get(usize::from(index)).copied().unwrap_or(0)
        } else {
            i32::from(index)
        }
    }

    pub(super) fn palette(&self) -> &[i32] {
        if matches!(self.kind, 5 | 6) {
            &[]
        } else {
            &self.colors
        }
    }

    pub(super) fn kind(&self) -> i32 {
        self.kind
    }
}

pub(super) fn first_frame(data: impl std::io::Read, count: i32, custom: bool) -> Option<Indexed> {
    let mut reader = gif::DecodeOptions::new().read_info(data).ok()?;
    let frame = reader.next_frame_info().ok()??;
    let (width, height) = (usize::from(frame.width), usize::from(frame.height));
    if !valid_size(width as i32, height as i32) {
        return None;
    }
    let interlaced = frame.interlaced;
    let transparent = frame.transparent;
    // Each prefix of the four passes covers every 8th, 4th, 2nd or all
    // rows. LZW emits this prefix contiguously in interlaced order.
    let row_step = if interlaced {
        1usize << (4 - count.clamp(1, 4))
    } else {
        1
    };
    let mut indices = vec![0; width * height.div_ceil(row_step)];
    if !reader.fill_buffer(&mut indices).ok()? {
        return None;
    }
    let table = reader.palette().ok()?;
    let mut kind = if transparent.is_some() {
        6
    } else if table == [0, 0, 0, 255, 255, 255] {
        12
    } else if table == FOUR_GRAYS {
        GRAY2
    } else if table == SIXTEEN_GRAYS {
        GRAY4
    } else if table == gray_png::DEFAULT_PALETTE.as_slice() {
        13
    } else if table == gray_png::GRAYS.as_slice() {
        GRAY_INDEXED
    } else {
        5
    };
    let mut colors = Vec::new();
    if matches!(kind, 5 | 6) {
        let entries = table.len() / 3;
        // GIFImageReader promotes 3, 5, 6 and 7 bits to a supported
        // packed or byte raster. Unused RGB entries remain black.
        let (storage, size) = match entries {
            2 => (12, 2),
            4 => (GRAY2, 4),
            8 | 16 => (GRAY4, 16),
            32 | 64 | 128 | 256 => (13, 256),
            _ => return None,
        };
        if custom {
            kind = storage;
        }
        let alpha = if kind == 5 { 0 } else { 255 };
        colors.resize(
            if custom { size } else { entries },
            i32::from_be_bytes([alpha, 0, 0, 0]),
        );
        for (color, &[r, g, b]) in colors.iter_mut().zip(table.as_chunks::<3>().0) {
            *color = i32::from_be_bytes([alpha, r, g, b]);
        }
        if let Some(t) = transparent {
            let index = usize::from(t).min(size - 1);
            if let Some(color) = colors.get_mut(index) {
                *color &= 0xffffff;
            }
        }
    }
    Some(Indexed {
        width,
        height,
        interlaced,
        row_step,
        kind,
        colors,
        indices,
    })
}

pub(super) fn decode<T: 'static>(
    caller: &mut Caller<'_, T>,
    data: &[u8],
    template: GuestArray,
    palette: &mut indexed::Output,
) -> Result<(GuestArray, i32, i32, i32)> {
    let Some(frame) = first_frame(data, 4, true) else {
        return Ok((template, 0, 0, -1));
    };
    palette.set(caller, template, frame.palette())?;
    let ty = template.ty(&*caller)?;
    let pre = ArrayRefPre::new(&mut *caller, ty);
    let result = ArrayRef::new(&mut *caller, &pre, &Val::I32(0), frame.indices.len() as u32)?;
    let passes: &[(usize, usize)] = if frame.interlaced { &PASSES } else { &[(0, 1)] };
    let mut rows = frame.indices.chunks_exact(frame.width);
    let mut packed = [0i32; 4096];
    for &(start, step) in passes {
        for y in (start..frame.height).step_by(step) {
            let mut offset = y * frame.width;
            for chunk in rows.next().unwrap().chunks(packed.len()) {
                let dst = &mut packed[..chunk.len()];
                for (out, &index) in dst.iter_mut().zip(chunk) {
                    *out = frame.color(index);
                }
                result.copy_i32_range_from_slice(&mut *caller, offset as u32, dst)?;
                offset += chunk.len();
            }
        }
    }
    Ok((result, frame.width as i32, frame.height as i32, frame.kind))
}

#[derive(Default)]
struct Node {
    children: [usize; 8],
    count: u32,
    sum: [u64; 3],
    leaf: bool,
    index: u8,
}

#[derive(Default)]
struct Palette {
    nodes: Vec<Node>,
    free: Vec<usize>,
    // A node enters the list when its second child is created.
    branches: [Vec<usize>; 8],
    colors: usize,
    transparent: bool,
}

fn branch([r, g, b, _]: [u8; 4], depth: usize) -> usize {
    let bit = 7 - depth;
    usize::from(((r >> bit & 1) << 2) | ((g >> bit & 1) << 1) | (b >> bit & 1))
}

impl Palette {
    fn insert(&mut self, pixel: [u8; 4]) {
        if pixel[3] != 255 {
            self.transparent = true;
        } else {
            let mut id = 0;
            for depth in 0..=8 {
                let node = &mut self.nodes[id];
                node.count += 1;
                for (sum, value) in node.sum.iter_mut().zip(pixel) {
                    *sum += u64::from(value);
                }
                if node.leaf {
                    break;
                }
                let slot = branch(pixel, depth);
                if node.children[slot] == 0 {
                    if node.children.iter().filter(|&&c| c != 0).count() == 1 {
                        self.branches[depth].push(id);
                    }
                    let leaf = depth == 7;
                    self.colors += usize::from(leaf);
                    let next = Node {
                        leaf,
                        ..Node::default()
                    };
                    let child = if let Some(child) = self.free.pop() {
                        self.nodes[child] = next;
                        child
                    } else {
                        self.nodes.push(next);
                        self.nodes.len() - 1
                    };
                    self.nodes[id].children[slot] = child;
                }
                id = self.nodes[id].children[slot];
            }
        }
        if self.colors + usize::from(self.transparent) > 256 {
            self.reduce();
        }
    }

    fn reduce(&mut self) {
        // Reproduce PaletteBuilder's predecessor selection, including the head
        // case. Visiting newest first matters for ties and repeated colors.
        let level = self
            .branches
            .iter_mut()
            .rev()
            .find(|v| !v.is_empty())
            .unwrap();
        let head = level.len() - 1;
        let mut choice = head;
        let mut count = self.nodes[level[head]].count;
        for i in (0..head).rev() {
            if self.nodes[level[i]].count < count {
                choice = if i + 1 == head { head } else { i };
                count = self.nodes[level[i + 1]].count;
            }
        }
        let id = level.remove(choice);
        // Below the deepest branch all paths are unary. Reuse their storage
        // so the tree stays bounded by palette size even for large rasters.
        for mut child in std::mem::take(&mut self.nodes[id].children) {
            if child == 0 {
                continue;
            }
            self.colors -= 1;
            while child != 0 {
                self.free.push(child);
                child = self.nodes[child]
                    .children
                    .into_iter()
                    .find(|&i| i != 0)
                    .unwrap_or(0);
            }
        }
        self.nodes[id].leaf = true;
        self.colors += 1;
    }

    fn emit(&mut self, id: usize, table: &mut Vec<u8>) {
        let node = &mut self.nodes[id];
        if node.leaf {
            node.index = (table.len() / 3) as u8;
            table.extend(node.sum.map(|v| (v / u64::from(node.count)) as u8));
        } else {
            for child in node.children {
                if child != 0 {
                    self.emit(child, table);
                }
            }
        }
    }

    fn index(&self, pixel: [u8; 4]) -> u8 {
        if pixel[3] != 255 {
            return 0;
        }
        let mut node = &self.nodes[0];
        for depth in 0..8 {
            if node.leaf {
                break;
            }
            node = &self.nodes[node.children[branch(pixel, depth)]];
        }
        node.index
    }
}

pub(super) fn encode(
    width: i32,
    height: i32,
    mut rgba: Vec<u8>,
    interlaced: bool,
) -> Option<Vec<u8>> {
    let width = u16::try_from(width).ok()?;
    let height = u16::try_from(height).ok()?;
    let mut palette = Palette::default();
    palette.nodes.push(Node::default());
    for &pixel in rgba.as_chunks::<4>().0.iter().rev() {
        palette.insert(pixel);
    }
    let mut table = Vec::with_capacity(768);
    if palette.transparent {
        table.extend([0; 3]);
    }
    palette.emit(0, &mut table);
    // Reuse the input buffer for the one-byte indices.
    let n = rgba.len() / 4;
    for i in 0..n {
        let pixel = rgba[4 * i..4 * i + 4].try_into().unwrap();
        rgba[i] = palette.index(pixel);
    }
    // Palette reduction depends on raster order. Reorder only the indices
    // in the unused part of the RGBA allocation, then let LZW borrow them.
    let (indices, spare) = rgba.split_at_mut(n);
    let pixels = if interlaced {
        let out = &mut spare[..n];
        let stride = usize::from(width);
        let mut rows = out.chunks_exact_mut(stride);
        for (start, step) in PASSES {
            for y in (start..usize::from(height)).step_by(step) {
                rows.next()?
                    .copy_from_slice(&indices[y * stride..(y + 1) * stride]);
            }
        }
        out
    } else {
        indices
    };
    encode_frame(
        width,
        height,
        pixels,
        interlaced,
        &table,
        palette.transparent.then_some(0),
    )
}

// Already in GIF pass order. Reuse the source palette and bypass the
// truecolor octree, including for images with only a few distinct indices.
pub(super) fn encode_samples(
    width: i32,
    height: i32,
    indices: &[u8],
    interlaced: bool,
    kind: i32,
    colors: &[i32],
) -> Option<Vec<u8>> {
    if !colors.is_empty() {
        let mut table = Vec::with_capacity(3 * colors.len());
        for color in colors {
            let [_, r, g, b] = color.to_be_bytes();
            table.extend([r, g, b]);
        }
        let transparent = colors.iter().position(|c| (*c as u32) >> 24 == 0);
        return encode_frame(
            width.try_into().ok()?,
            height.try_into().ok()?,
            indices,
            interlaced,
            &table,
            transparent.map(|i| i as u8),
        );
    }
    let table: &[u8] = match kind {
        10 | GRAY_INDEXED => gray_png::GRAYS.as_slice(),
        12 => &[0, 0, 0, 255, 255, 255],
        GRAY2 => &FOUR_GRAYS,
        GRAY4 => &SIXTEEN_GRAYS,
        13 => gray_png::DEFAULT_PALETTE.as_slice(),
        _ => return None,
    };
    encode_frame(
        width.try_into().ok()?,
        height.try_into().ok()?,
        indices,
        interlaced,
        table,
        None,
    )
}

fn encode_frame(
    width: u16,
    height: u16,
    pixels: &[u8],
    interlaced: bool,
    table: &[u8],
    transparent: Option<u8>,
) -> Option<Vec<u8>> {
    let frame = Frame {
        width,
        height,
        interlaced,
        transparent,
        buffer: std::borrow::Cow::Borrowed(pixels),
        ..Frame::default()
    };
    let mut writer = Encoder::new(Vec::new(), width, height, table).ok()?;
    let header = writer.get_ref().len();
    writer.write_frame(&frame).ok()?;
    let mut bytes = writer.into_inner().ok()?;
    // The encoder always emits a Graphic Control Extension. Like ImageIO,
    // omit it for opaque single-frame images without timing metadata.
    if transparent.is_none() && bytes.get(header..header + 3) == Some(&[0x21, 0xf9, 4]) {
        bytes.drain(header..header + 8);
    } else if transparent.is_some() {
        // ImageIO uses disposal method "none" for a synthesized control
        // extension. The gif crate defaults to "doNotDispose".
        *bytes.get_mut(header + 3)? = 1;
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reduce_and_reuse_nodes_across_the_color_cube() {
        let mut palette = Palette::default();
        palette.nodes.push(Node::default());
        for r in (0..=255).step_by(7) {
            for g in (0..=255).step_by(7) {
                for b in (0..=255).step_by(7) {
                    palette.insert([r, g, b, 255]);
                    assert!(palette.colors <= 256);
                }
            }
        }
        palette.insert([0; 4]);
        assert!(palette.colors <= 255);
        // At most 257 active paths, each with eight color bits.
        assert!(palette.nodes.len() <= 1 + 257 * 8);
        let mut table = vec![0; 3];
        palette.emit(0, &mut table);
        assert_eq!(table.len(), (palette.colors + 1) * 3);
        assert_eq!(palette.index([255, 255, 255, 254]), 0);
        assert_ne!(palette.index([255, 255, 255, 255]), 0);
    }

    #[test]
    fn reject_dimensions_which_do_not_fit_gif() {
        assert!(encode(65536, 1, vec![], true).is_none());
        assert!(encode(1, 65536, vec![], false).is_none());
    }
}
