//! Stable merge sort for a view of a filtered table. The model owns the
//! comparator, which may call back into application code. Yield at each
//! comparison with both model row indices, keeping only four integer cursors.
pub trait RowBuffers {
    type Error;
    fn len(&self, scratch: bool) -> usize;
    fn read(&mut self, scratch: bool, i: usize) -> Result<i32, Self::Error>;
    fn write(&mut self, scratch: bool, i: usize, row: i32) -> Result<(), Self::Error>;
}
#[derive(Default, Clone, Copy)]
pub struct MergeCursor {
    pub width: usize,
    pub dest: usize,
    pub left: usize,
    pub right: usize,
}
impl MergeCursor {
    /// Start with width zero. The returned pair is passed to the Java
    /// comparator. Completion leaves the inverse in the scratch buffer.
    pub fn advance<B: RowBuffers>(
        &mut self,
        rows: &mut B,
        comparison: i32,
    ) -> Result<Option<(i32, i32)>, B::Error> {
        let n = rows.len(false);
        let mut result = if self.width == 0 {
            self.width = 1;
            self.right = n.min(1);
            None
        } else {
            Some(comparison)
        };
        while self.width < n {
            let scratch = self.width.trailing_zeros() & 1 != 0;
            let span = 2 * self.width;
            let begin = self.dest / span * span;
            let mid = (begin + self.width).min(n);
            let end = (begin + span).min(n);
            let take_left = if self.left >= mid {
                false
            } else if self.right >= end {
                true
            } else if let Some(cmp) = result.take() {
                cmp <= 0
            } else {
                return Ok(Some((
                    rows.read(scratch, self.left)?,
                    rows.read(scratch, self.right)?,
                )));
            };
            let index = if take_left {
                let i = self.left;
                self.left += 1;
                i
            } else {
                let i = self.right;
                self.right += 1;
                i
            };
            let value = rows.read(scratch, index)?;
            rows.write(!scratch, self.dest, value)?;
            self.dest += 1;
            if self.dest == end {
                if end == n {
                    self.width = span;
                    self.dest = 0;
                }
                self.left = self.dest;
                self.right = (self.left + self.width).min(n);
            }
        }
        if self.width.trailing_zeros() & 1 != 0 {
            for i in 0..n {
                let value = rows.read(true, i)?;
                rows.write(false, i, value)?;
            }
        }
        for i in 0..rows.len(true) {
            rows.write(true, i, -1)?;
        }
        for i in 0..n {
            let model = rows.read(false, i)?;
            rows.write(true, model as usize, i as i32)?;
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    impl RowBuffers for [Vec<i32>; 2] {
        type Error = ();
        fn len(&self, s: bool) -> usize {
            self[usize::from(s)].len()
        }
        fn read(&mut self, s: bool, i: usize) -> Result<i32, ()> {
            Ok(self[usize::from(s)][i])
        }
        fn write(&mut self, s: bool, i: usize, v: i32) -> Result<(), ()> {
            self[usize::from(s)][i] = v;
            Ok(())
        }
    }
    #[test]
    fn stable_filtered_view_and_inverse() {
        for n in 0..130 {
            let mut order: Vec<i32> = (0..n).filter(|i| i % 4 != 2).collect();
            let mut buffers = [order.clone(), vec![0; n as usize]];
            let key = |i: i32| (i * 103 + 9) % 11;
            order.sort_by_key(|&i| key(i));
            let mut cursor = MergeCursor::default();
            let mut cmp = 0;
            while let Some((a, b)) = cursor.advance(&mut buffers, cmp).unwrap() {
                cmp = key(a) - key(b);
            }
            assert_eq!(buffers[0], order);
            for i in 0..n {
                assert_eq!(
                    buffers[1][i as usize],
                    order.iter().position(|&v| v == i).map_or(-1, |j| j as i32)
                );
            }
        }
    }
}
