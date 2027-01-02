//! Recode a baseline interleaved scan when a caller supplies different
//! Huffman tables. The encoder still owns the DCT, sampling and quantization.
//! Only symbols are replaced. Coefficient magnitudes are copied bit-for-bit.

use super::jpeg_tables::table_segments;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Spec<'a> {
    counts: &'a [u8],
    values: &'a [u8],
}

fn specs(data: &[u8]) -> Option<[Option<Spec<'_>>; 4]> {
    let mut result = [None; 4];
    let mut stream = &table_segments(data)?[2..];
    while !stream.is_empty() {
        while stream.first() == Some(&0xff) {
            stream = &stream[1..];
        }
        let (&marker, body) = stream.split_first()?;
        let n = u16::from_be_bytes(body.get(..2)?.try_into().ok()?) as usize;
        stream = body.get(n..)?;
        if marker != 0xc4 {
            continue;
        }
        let mut defs = body.get(2..n)?;
        while !defs.is_empty() {
            let (&id, def) = defs.split_first()?;
            let counts = def.get(..16)?;
            let size = counts.iter().map(|&n| usize::from(n)).sum::<usize>();
            let values = def.get(16..16 + size)?;
            defs = def.get(16 + size..)?;
            match id {
                0 | 1 | 16 | 17 => {
                    result[usize::from(id & 1) * 2 + usize::from(id >> 4)] =
                        Some(Spec { counts, values })
                }
                2 | 3 | 18 | 19 => (),
                _ => return None,
            }
        }
    }
    Some(result)
}

// First canonical code and index for each length; direct map for emission.
struct Codebook {
    first: [u32; 16],
    base: [usize; 16],
    symbols: Vec<u8>,
    output: [(u16, u8); 256],
}
impl Codebook {
    fn new(src: Spec<'_>, dst: Spec<'_>) -> Option<Self> {
        let mut book = Self {
            first: [0; 16],
            base: [0; 16],
            symbols: src.values.to_vec(),
            output: [(0, 0); 256],
        };
        for (reading, spec) in [(true, src), (false, dst)] {
            let mut code = 0u32;
            let mut base = 0;
            for (i, &count) in spec.counts.iter().enumerate() {
                let end = code + u32::from(count);
                // All-ones is reserved for padding.
                if end >= 1 << (i + 1) {
                    return None;
                }
                if reading {
                    book.first[i] = code;
                    book.base[i] = base;
                } else {
                    for j in 0..count as usize {
                        let symbol = spec.values[base + j] as usize;
                        if book.output[symbol].1 != 0 {
                            return None;
                        }
                        book.output[symbol] = ((code + j as u32) as u16, (i + 1) as u8);
                    }
                }
                base += count as usize;
                code = end << 1;
            }
        }
        Some(book)
    }
    fn symbol(&self, scan: &mut Scan<'_>) -> Option<u8> {
        let mut code = 0;
        for i in 0..16 {
            code = code * 2 + scan.read(1)?;
            let end = self.base.get(i + 1).copied().unwrap_or(self.symbols.len());
            if code >= self.first[i] && code - self.first[i] < (end - self.base[i]) as u32 {
                let sym = self.symbols[self.base[i] + (code - self.first[i]) as usize];
                let (bits, n) = self.output[sym as usize];
                if n == 0 {
                    return None;
                }
                scan.write(u32::from(bits), n);
                return Some(sym);
            }
        }
        None
    }
}

struct Scan<'a> {
    input: &'a [u8],
    pending: u32,
    available: u8,
    output: Vec<u8>,
    bits: u32,
    used: u8,
}
impl Scan<'_> {
    fn read(&mut self, n: u8) -> Option<u32> {
        while self.available < n {
            let (&v, rest) = self.input.split_first()?;
            self.input = if v == 0xff {
                rest.strip_prefix(&[0])?
            } else {
                rest
            };
            self.pending = (self.pending << 8) | u32::from(v);
            self.available += 8;
        }
        self.available -= n;
        Some((self.pending >> self.available) & ((1 << n) - 1))
    }
    fn write(&mut self, v: u32, n: u8) {
        self.bits = (self.bits << n) | v;
        self.used += n;
        while self.used >= 8 {
            self.used -= 8;
            let v = (self.bits >> self.used) as u8;
            self.output.push(v);
            if v == 0xff {
                self.output.push(0);
            }
        }
    }
    fn copy(&mut self, n: u8) -> Option<()> {
        let v = self.read(n)?;
        self.write(v, n);
        Some(())
    }
    fn block(&mut self, dc: &Codebook, ac: &Codebook) -> Option<()> {
        let size = dc.symbol(self)?;
        if size > 11 {
            return None;
        }
        self.copy(size)?;
        let mut pos = 1;
        while pos < 64 {
            let symbol = ac.symbol(self)?;
            if symbol == 0 {
                break;
            }
            let n = symbol & 15;
            if n > 10 || (n == 0 && symbol != 0xf0) {
                return None;
            }
            pos += (symbol >> 4) + 1;
            if pos > 64 {
                return None;
            }
            self.copy(n)?;
        }
        Some(())
    }
}

pub(super) struct Recode {
    books: Vec<Codebook>,
    markers: Vec<u8>,
}
impl Recode {
    pub(super) fn new(source: &[u8], target: &[u8]) -> Option<Self> {
        let src = specs(source)?;
        let dst = specs(target)?;
        let mut books = Vec::new();
        let mut markers = Vec::new();
        if src != dst {
            for i in 0..4 {
                let spec = dst[i]?;
                books.push(Codebook::new(src[i]?, spec)?);
                markers.extend([0xff, 0xc4]);
                markers.extend(((19 + spec.values.len()) as u16).to_be_bytes());
                markers.push(((i % 2) * 16 + i / 2) as u8);
                markers.extend(spec.counts);
                markers.extend(spec.values);
            }
        }
        Some(Self { books, markers })
    }

    pub(super) fn update_tables(&self, tables: &mut Vec<u8>) -> Option<()> {
        if self.markers.is_empty() {
            return Some(());
        }
        let mut rest = &table_segments(tables)?[2..];
        let mut result = vec![0xff, 0xd8];
        while !rest.is_empty() {
            let n = u16::from_be_bytes(rest.get(2..4)?.try_into().ok()?) as usize;
            if rest[1] != 0xc4 {
                result.extend_from_slice(rest.get(..n + 2)?);
            }
            rest = rest.get(n + 2..)?;
        }
        result.extend(&self.markers);
        result.extend([0xff, 0xd9]);
        *tables = result;
        Some(())
    }

    pub(super) fn apply(&self, out: &mut Vec<u8>, start: usize) -> Option<()> {
        if self.books.is_empty() {
            return Some(());
        }
        // This path receives only jpeg-encoder's three-component baseline
        // stream, using either 4:2:0 or 4:4:4 and no restart markers.
        let mut rest = out.get(start..)?.strip_prefix(&[0xff, 0xd8])?;
        let mut frame = None;
        loop {
            let (&marker, body) = rest.strip_prefix(&[0xff])?.split_first()?;
            let size = u16::from_be_bytes(body.get(..2)?.try_into().ok()?) as usize;
            rest = body.get(size..)?;
            if matches!(marker, 0xc0 | 0xc1) {
                let h = u16::from_be_bytes(body.get(3..5)?.try_into().ok()?) as usize;
                let w = u16::from_be_bytes(body.get(5..7)?.try_into().ok()?) as usize;
                let sampling = match *body.get(9)? {
                    0x11 => 1,
                    0x22 => 2,
                    _ => return None,
                };
                frame = Some((
                    w.div_ceil(8 * sampling) * h.div_ceil(8 * sampling),
                    sampling * sampling,
                ));
            }
            if marker == 0xda {
                break;
            }
        }
        let (units, blocks) = frame?;
        let header = out.len() - rest.len();
        let mut scan = Scan {
            input: rest.strip_suffix(&[0xff, 0xd9])?,
            pending: 0,
            available: 0,
            output: Vec::with_capacity(rest.len()),
            bits: 0,
            used: 0,
        };
        for _ in 0..units {
            for _ in 0..blocks {
                scan.block(&self.books[0], &self.books[1])?;
            }
            for _ in 0..2 {
                scan.block(&self.books[2], &self.books[3])?;
            }
        }
        if !scan.input.is_empty() {
            return None;
        }
        if scan.used > 0 {
            let pad = 8 - scan.used;
            scan.write((1 << pad) - 1, pad);
        }
        let data = scan.output;
        out.truncate(header);
        out.extend(data);
        out.extend([0xff, 0xd9]);
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{decode_image, jpeg::restore, jpeg_tables::abbreviate};
    use super::*;

    #[test]
    fn custom_tables_preserve_pixels_and_preceding_blocks() {
        let rgb: Vec<u8> = (0..63 * 41 * 3).map(|i| (i * 73) as u8).collect();
        for quality in [70, 95] {
            let mut out = vec![42; 17];
            jpeg_encoder::Encoder::new(&mut out, quality)
                .encode(&rgb, 63, 41, jpeg_encoder::ColorType::Rgb)
                .unwrap();
            let expected = decode_image(&out[17..]).unwrap();
            let mut shared = Vec::new();
            abbreviate(&mut out, 17, &mut shared).unwrap();
            let mut custom = shared.clone();
            for (i, pair) in shared.windows(2).enumerate() {
                if pair == [0xff, 0xc4] {
                    custom.swap(i + 21, i + 24);
                }
            }
            let map = Recode::new(&shared, &custom).unwrap();
            assert_eq!(map.books.len(), 4);
            let mut truncated = out[..out.len() / 2].to_vec();
            truncated.extend([0xff, 0xd9]);
            assert!(map.apply(&mut truncated, 17).is_none());
            map.apply(&mut out, 17).unwrap();
            assert_eq!(&out[..17], &[42; 17]);
            map.update_tables(&mut shared).unwrap();
            assert!(specs(&shared) == specs(&custom));
            let actual = decode_image(&restore(&out[17..], &shared).unwrap()).unwrap();
            assert_eq!(
                actual.peek_pixels().unwrap(),
                expected.peek_pixels().unwrap()
            );
        }
    }

    #[test]
    fn rejects_reserved_all_ones_code_and_duplicate_symbols() {
        let src = Spec {
            counts: &[0, 2],
            values: &[0, 1],
        };
        assert!(
            Codebook::new(
                src,
                Spec {
                    counts: &[2],
                    ..src
                }
            )
            .is_none()
        );
        assert!(
            Codebook::new(
                src,
                Spec {
                    values: &[1, 1],
                    ..src
                }
            )
            .is_none()
        );
    }
}
