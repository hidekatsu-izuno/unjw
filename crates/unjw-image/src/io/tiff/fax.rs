/*
 * Copyright (c) 2005, 2016, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.  Oracle designates this
 * particular file as subject to the "Classpath" exception as provided
 * by Oracle in the LICENSE file that accompanied this code.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */
//! ITU-T T.4 and T.6 for one independent TIFF strip or tile.
//! Run codewords transcribed from the OpenJDK TIFFFaxCompressor tables.
//! A leading sentinel preserves the length of codes starting with zeros.
//! Indices 0..64 terminate runs. Indices 64..104 add 64..2560 pixels.
const WHITE: [u16; 104] = [
    0x135, 0x47, 0x17, 0x18, 0x1b, 0x1c, 0x1e, 0x1f, 0x33, 0x34, 0x27, 0x28, 0x48, 0x43, 0x74,
    0x75, 0x6a, 0x6b, 0xa7, 0x8c, 0x88, 0x97, 0x83, 0x84, 0xa8, 0xab, 0x93, 0xa4, 0x98, 0x102,
    0x103, 0x11a, 0x11b, 0x112, 0x113, 0x114, 0x115, 0x116, 0x117, 0x128, 0x129, 0x12a, 0x12b,
    0x12c, 0x12d, 0x104, 0x105, 0x10a, 0x10b, 0x152, 0x153, 0x154, 0x155, 0x124, 0x125, 0x158,
    0x159, 0x15a, 0x15b, 0x14a, 0x14b, 0x132, 0x133, 0x134, 0x3b, 0x32, 0x57, 0xb7, 0x136, 0x137,
    0x164, 0x165, 0x168, 0x167, 0x2cc, 0x2cd, 0x2d2, 0x2d3, 0x2d4, 0x2d5, 0x2d6, 0x2d7, 0x2d8,
    0x2d9, 0x2da, 0x2db, 0x298, 0x299, 0x29a, 0x58, 0x29b, 0x808, 0x80c, 0x80d, 0x1012, 0x1013,
    0x1014, 0x1015, 0x1016, 0x1017, 0x101c, 0x101d, 0x101e, 0x101f,
];
const BLACK: [u16; 104] = [
    0x437, 0xa, 0x7, 0x6, 0xb, 0x13, 0x12, 0x23, 0x45, 0x44, 0x84, 0x85, 0x87, 0x104, 0x107, 0x218,
    0x417, 0x418, 0x408, 0x867, 0x868, 0x86c, 0x837, 0x828, 0x817, 0x818, 0x10ca, 0x10cb, 0x10cc,
    0x10cd, 0x1068, 0x1069, 0x106a, 0x106b, 0x10d2, 0x10d3, 0x10d4, 0x10d5, 0x10d6, 0x10d7, 0x106c,
    0x106d, 0x10da, 0x10db, 0x1054, 0x1055, 0x1056, 0x1057, 0x1064, 0x1065, 0x1052, 0x1053, 0x1024,
    0x1037, 0x1038, 0x1027, 0x1028, 0x1058, 0x1059, 0x102b, 0x102c, 0x105a, 0x1066, 0x1067, 0x40f,
    0x10c8, 0x10c9, 0x105b, 0x1033, 0x1034, 0x1035, 0x206c, 0x206d, 0x204a, 0x204b, 0x204c, 0x204d,
    0x2072, 0x2073, 0x2074, 0x2075, 0x2076, 0x2077, 0x2052, 0x2053, 0x2054, 0x2055, 0x205a, 0x205b,
    0x2064, 0x2065, 0x808, 0x80c, 0x80d, 0x1012, 0x1013, 0x1014, 0x1015, 0x1016, 0x1017, 0x101c,
    0x101d, 0x101e, 0x101f,
];

// Compile the two prefix trees once. Each leaf stores -(index+1).
const fn tree(words: &[u16; 104]) -> [[i16; 2]; 128] {
    let mut nodes = [[0; 2]; 128];
    let mut next = 1;
    let mut i = 0;
    while i < words.len() {
        let word = words[i];
        let mut n = word.ilog2();
        let mut at = 0;
        while n > 0 {
            n -= 1;
            let bit = ((word >> n) & 1) as usize;
            let edge = &mut nodes[at][bit];
            if n == 0 {
                assert!(*edge == 0);
                *edge = -(i as i16) - 1;
            } else {
                if *edge == 0 {
                    *edge = next;
                    next += 1;
                }
                at = *edge as usize;
            }
        }
        i += 1;
    }
    nodes
}
static TREES: [[[i16; 2]; 128]; 2] = [tree(&WHITE), tree(&BLACK)];
// Vertical offsets -3..=3, horizontal and pass (with sentinel).
const V: [u16; 7] = [
    0b10000010, 0b1000010, 0b1010, 0b11, 0b1011, 0b1000011, 0b10000011,
];
const H: u16 = 0b1001;
const PASS: u16 = 0b10001;
const EOL: u16 = 0x1001;

struct Writer<'a> {
    out: &'a mut Vec<u8>,
    bits: u32,
    n: u32,
}
impl Writer<'_> {
    fn put(&mut self, word: u16) {
        let len = word.ilog2();
        self.bits = (self.bits << len) | (u32::from(word) ^ (1 << len));
        self.n += len;
        while self.n >= 8 {
            self.n -= 8;
            self.out.push((self.bits >> self.n) as u8);
        }
    }
    fn align(&mut self) {
        if self.n != 0 {
            self.out.push((self.bits << (8 - self.n)) as u8);
            self.n = 0;
        }
    }
    fn run(&mut self, black: bool, mut len: usize) {
        let codes = if black { &BLACK } else { &WHITE };
        while len >= 64 {
            let n = (len / 64).min(40);
            self.put(codes[63 + n]);
            len -= 64 * n;
        }
        self.put(codes[len]);
    }
}

// Track three upcoming transitions, so b1 and b2 are available for either
// color. Advancing only past a0 keeps even alternating pixels linear in width.
fn reference(row: &[u8]) -> impl FnMut(usize, bool, bool) -> (usize, usize) + '_ {
    let mut prev = 0;
    let mut changes = row
        .iter()
        .enumerate()
        .filter_map(move |(i, &v)| {
            let changed = v != prev;
            prev = v;
            changed.then_some(i)
        })
        .chain(std::iter::repeat(row.len()));
    let mut points: [usize; 3] = std::array::from_fn(|_| changes.next().unwrap());
    let mut odd = false;
    move |x, black, first| {
        while !first && points[0] <= x && points[0] < row.len() {
            points = [points[1], points[2], changes.next().unwrap()];
            odd = !odd;
        }
        let i = usize::from(odd != black);
        (points[i], points[i + 1])
    }
}

pub(super) fn encode(data: &[u8], width: usize, mode: i32, out: &mut Vec<u8>) {
    let mut w = Writer { out, bits: 0, n: 0 };
    let white = vec![0; width];
    let mut previous = &white[..];
    for (y, row) in data.chunks_exact(width).enumerate() {
        let one_d = mode == 2 || (mode == 3 && y % 2 == 0);
        if mode == 3 {
            w.put(EOL);
            w.put(2 + u16::from(one_d));
        }
        let mut bounds = reference(previous);
        let mut x = 0;
        let mut black = false;
        let mut first = true;
        let mut end = 0;
        while x < width {
            while end < width && row[end] == u8::from(black) {
                end += 1;
            }
            if one_d {
                w.run(black, end - x);
            } else {
                let (b1, b2) = bounds(x, black, first);
                first = false;
                if b2 < end {
                    w.put(PASS);
                    x = b2;
                    continue;
                }
                if end.abs_diff(b1) <= 3 {
                    w.put(V[end + 3 - b1]);
                } else {
                    w.put(H);
                    w.run(black, end - x);
                    x = end;
                    while end < width && row[end] != u8::from(black) {
                        end += 1;
                    }
                    w.run(!black, end - x);
                    x = end;
                    continue;
                }
            }
            black = !black;
            x = end;
        }
        if mode == 2 {
            w.align();
        }
        previous = row;
    }
    if mode == 3 {
        for _ in 0..6 {
            w.put(EOL);
            w.put(3);
        }
    }
    if mode == 4 {
        w.put(EOL);
        w.put(EOL);
    }
    w.align();
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    reverse: bool,
}
impl Reader<'_> {
    fn bit(&mut self) -> Option<u16> {
        let byte = *self.data.get(self.pos / 8)?;
        let shift = if self.reverse {
            self.pos % 8
        } else {
            7 - self.pos % 8
        };
        self.pos += 1;
        Some(((byte >> shift) & 1).into())
    }
    fn run(&mut self, black: bool, limit: usize) -> Option<usize> {
        let mut total = 0;
        let tree = &TREES[usize::from(black)];
        loop {
            let mut at = 0;
            let index = loop {
                let edge = tree[at][self.bit()? as usize];
                if edge == 0 {
                    return None;
                }
                if edge < 0 {
                    break (-edge - 1) as usize;
                }
                at = edge as usize;
            };
            total += if index < 64 { index } else { (index - 63) * 64 };
            if total > limit {
                return None;
            }
            if index < 64 {
                return Some(total);
            }
        }
    }
    fn mode(&mut self) -> Option<u16> {
        let mut word = 1;
        for _ in 0..7 {
            word = (word << 1) | self.bit()?;
            if word == H || word == PASS || V.contains(&word) {
                return Some(word);
            }
        }
        None
    }
    fn row(&mut self, previous: &[u8], row: &mut [u8], one_d: bool) -> Option<()> {
        let mut bounds = reference(previous);
        let mut x = 0;
        let mut black = false;
        let mut first = true;
        while x < row.len() {
            let start = x;
            let mut toggle = true;
            let end = if one_d {
                x + self.run(black, row.len() - x)?
            } else {
                let (b1, b2) = bounds(x, black, first);
                match self.mode()? {
                    PASS => {
                        toggle = false;
                        b2
                    }
                    H => {
                        let mid = x + self.run(black, row.len() - x)?;
                        row[x..mid].fill(u8::from(black));
                        black = !black;
                        x = mid;
                        x + self.run(black, row.len() - x)?
                    }
                    v => (b1 + V.iter().position(|&code| code == v)?).checked_sub(3)?,
                }
            };
            // A zero-length leading white run is legal. Every subsequent
            // operation must move right, even on corrupt input.
            if end == start && !first {
                return None;
            }
            row.get_mut(x..end)?.fill(u8::from(black));
            first = false;
            x = end;
            black ^= toggle;
        }
        Some(())
    }
}

pub(super) fn decode(
    input: &[u8],
    width: usize,
    height: usize,
    mode: u32,
    options: u32,
    reverse: bool,
) -> Option<Vec<u8>> {
    if options & !5 != 0 || (mode != 3 && options != 0) {
        return None;
    }
    let mut reader = Reader {
        data: input,
        pos: 0,
        reverse,
    };
    let stride = width.div_ceil(8);
    let mut data = vec![0; stride * height];
    let mut previous = vec![0; width];
    let mut row = vec![0; width];
    for out in data.chunks_exact_mut(stride) {
        let one_d = match mode {
            2 => {
                reader.pos = reader.pos.next_multiple_of(8);
                true
            }
            3 => {
                let start = reader.pos;
                while reader.bit()? == 0 {}
                if reader.pos - start < 12 {
                    return None;
                }
                options & 1 == 0 || reader.bit()? != 0
            }
            4 => false,
            _ => return None,
        };
        reader.row(&previous, &mut row, one_d)?;
        for (byte, pixels) in out.iter_mut().zip(row.chunks(8)) {
            for (i, &v) in pixels.iter().enumerate() {
                *byte |= v << (7 - i);
            }
        }
        std::mem::swap(&mut previous, &mut row);
    }
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_short_long_and_alternating_runs() {
        for width in [1, 2, 7, 8, 9, 63, 64, 65, 151, 2560, 2701, 5143] {
            let mut pixels = vec![0u8; 16 * width];
            let mut seed = 123u32;
            for (i, p) in pixels.iter_mut().enumerate() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *p = match i / width {
                    0 => 0,
                    1 => 1,
                    2 => u8::from(i % 2 == 0),
                    3 => u8::from(i % 2 != 0),
                    4..=9 => u8::from((i % width + i / width) % 47 < 23),
                    _ => (seed >> 31) as u8,
                };
            }
            for mode in [2, 3, 4] {
                let mut stream = vec![];
                encode(&pixels, width, mode, &mut stream);
                for reverse in [false, true] {
                    if reverse {
                        stream.iter_mut().for_each(|v| *v = v.reverse_bits());
                    }
                    let data = decode(
                        &stream,
                        width,
                        16,
                        mode as u32,
                        u32::from(mode == 3),
                        reverse,
                    )
                    .unwrap();
                    for (i, p) in pixels.iter().enumerate() {
                        let b = data[i / width * width.div_ceil(8) + (i % width) / 8];
                        assert_eq!(
                            (b >> (7 - i % width % 8)) & 1,
                            *p,
                            "mode {mode}, width {width}, i {i}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn one_dimensional_group_three_and_byte_aligned_eol() {
        // One row of eight white pixels. Only mixed-mode T.4 has a line tag.
        assert_eq!(
            decode(&[0x00, 0x19, 0x80], 8, 1, 3, 0, false),
            Some(vec![0])
        );
        assert_eq!(
            decode(&[0x00, 0x01, 0x98], 8, 1, 3, 4, false),
            Some(vec![0])
        );
        assert!(decode(&[0x00, 0x01, 0x98], 8, 1, 3, 2, false).is_none());
    }

    #[test]
    fn malformed_rows_fail_without_overrunning_output() {
        // White run of 8 (10011) cannot fit in a row of 7.
        assert!(decode(&[0x98], 7, 1, 2, 0, false).is_none());
        assert!(decode(&[0; 10], 8, 1, 3, 1, false).is_none());
        assert!(decode(&[0], 8, 1, 4, 0, false).is_none());
        assert!(decode(&[0x80], 8, 9, 4, 0, false).is_none());
    }
}
