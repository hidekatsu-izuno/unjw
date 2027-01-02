//! Decode each BMP command once, in file order. Rows outside the selection
//! consume commands without expanding runs or allocating an image buffer.
pub(super) struct Decoder<'a> {
    input: &'a [u8],
    width: usize,
    four: bool,
    x: usize,
    y: usize,
    done: bool,
    pub line: Vec<u8>,
}

impl<'a> Decoder<'a> {
    pub fn new(input: &'a [u8], width: usize, four: bool) -> Self {
        Self {
            input,
            width,
            four,
            x: 0,
            y: 0,
            done: false,
            line: Vec::new(),
        }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (bytes, rest) = self.input.split_at_checked(n)?;
        self.input = rest;
        Some(bytes)
    }

    // False means a delta or end marker skipped this row. In an existing
    // raster those rows must not be overwritten.
    pub fn row(&mut self, target: usize) -> Option<bool> {
        if self.done || self.y > target {
            return Some(false);
        }
        self.line.resize(self.width, 0);
        self.line.fill(0);
        while self.y <= target {
            let [count, value] = *self.take(2)?.first_chunk::<2>()?;
            let selected = self.y == target;
            let length = match (count, value) {
                (0, 0) => {
                    self.x = 0;
                    self.y += 1;
                    if selected {
                        return Some(true);
                    }
                    continue;
                }
                (0, 1) => {
                    self.done = true;
                    return Some(selected && self.x != 0);
                }
                (0, 2) => {
                    let [dx, dy] = *self.take(2)?.first_chunk::<2>()?;
                    self.x += usize::from(dx);
                    self.y += usize::from(dy);
                    if self.x > self.width {
                        return None;
                    }
                    if selected && dy != 0 {
                        return Some(true);
                    }
                    continue;
                }
                (0, n) | (n, _) => usize::from(n),
            };
            let start = self.x;
            self.x += length;
            if self.x > self.width {
                return None;
            }
            if count == 0 {
                // Absolute packets are padded to a 16-bit boundary, including
                // the final partially used byte for an odd RLE4 count.
                let bytes = if self.four {
                    length.div_ceil(2)
                } else {
                    length
                };
                let data = self.take(bytes.next_multiple_of(2))?;
                if selected {
                    let dst = &mut self.line[start..self.x];
                    if self.four {
                        for (i, sample) in dst.iter_mut().enumerate() {
                            *sample = (data[i / 2] >> (4 - 4 * (i % 2))) & 15;
                        }
                    } else {
                        dst.copy_from_slice(&data[..length]);
                    }
                }
            } else if selected {
                let dst = &mut self.line[start..self.x];
                if self.four {
                    for (i, sample) in dst.iter_mut().enumerate() {
                        *sample = if i % 2 == 0 { value >> 4 } else { value & 15 };
                    }
                } else {
                    dst.fill(value);
                }
            }
        }
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::Decoder;

    #[test]
    fn malformed_packets_fail_before_writing_past_the_row() {
        for data in [
            &[4][..],                  // incomplete run
            &[5, 1, 0, 1],             // too many pixels
            &[0, 2, 2],                // incomplete delta
            &[3, 7, 0, 2, 2, 0, 0, 1], // delta past right edge
            &[0, 4, 0xab],             // incomplete literals
            &[0, 5, 1, 2, 3, 4, 5, 0], // absolute count exceeds width
        ] {
            for four in [false, true] {
                assert_eq!(Decoder::new(data, 4, four).row(0), None);
            }
        }
        assert_eq!(Decoder::new(&[0, 3, 1, 2, 3], 3, false).row(0), None);
        assert_eq!(
            Decoder::new(&[0, 5, 0x12, 0x34, 0x50], 5, true).row(0),
            None
        );
    }

    #[test]
    fn delta_leaves_intervening_rows_untouched() {
        let mut decoder = Decoder::new(&[2, 0x12, 0, 2, 1, 2, 2, 0x34, 0, 1], 5, true);
        assert_eq!(decoder.row(0), Some(true));
        assert_eq!(decoder.line, [1, 2, 0, 0, 0]);
        assert_eq!(decoder.row(1), Some(false));
        assert_eq!(decoder.row(2), Some(true));
        assert_eq!(decoder.line, [0, 0, 0, 3, 4]);
        assert_eq!(decoder.row(3), Some(false));
    }

    #[test]
    fn skip_unselected_rows_and_unpack_odd_literal_count() {
        let mut decoder = Decoder::new(
            &[5, 0x95, 0, 0, 0, 5, 0x12, 0x34, 0x5f, 0xaa, 0, 1],
            5,
            true,
        );
        assert_eq!(decoder.row(1), Some(true));
        assert_eq!(decoder.line, [1, 2, 3, 4, 5]);
    }
}
