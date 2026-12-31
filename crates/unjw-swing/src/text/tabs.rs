//! TabSet operations preserve application-defined TabStop callbacks.
pub trait Tabs {
    type Tab: Copy;
    type Error;
    fn tab(&mut self, other: bool, index: i32) -> Result<Option<Self::Tab>, Self::Error>;
    fn position(&mut self, index: i32) -> Result<f32, Self::Error>;
    fn same(&mut self, l: Option<Self::Tab>, r: Option<Self::Tab>) -> Result<bool, Self::Error>;
    fn equal(&mut self, l: Self::Tab, r: Option<Self::Tab>) -> Result<bool, Self::Error>;
    fn hash(&mut self, tab: Self::Tab) -> Result<i32, Self::Error>;
    fn index(&mut self, count: i32, value: Option<Self::Tab>) -> Result<i32, Self::Error> {
        for i in (0..count).rev() {
            let tab = self.tab(false, i)?;
            if self.same(tab, value)? {
                return Ok(i);
            }
        }
        Ok(-1)
    }
    fn after(&mut self, count: i32, location: f32) -> Result<i32, Self::Error> {
        first_after(count, location, |i| self.position(i))
    }
    fn equal_tabs(&mut self, count: i32) -> Result<bool, Self::Error> {
        for i in 0..count {
            let l = self.tab(false, i)?;
            let r = self.tab(true, i)?;
            let matches = match l {
                Some(l) => self.equal(l, r)?,
                None => r.is_none(),
            };
            if !matches {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn hash_code(&mut self, count: i32) -> Result<i32, Self::Error> {
        let mut value = 0;
        for i in 0..count {
            if let Some(tab) = self.tab(false, i)? {
                value ^= self.hash(tab)?;
            }
        }
        Ok(value.min(i32::MAX - 1))
    }
}
pub fn first_after<E>(
    count: i32,
    x: f32,
    mut position: impl FnMut(i32) -> Result<f32, E>,
) -> Result<i32, E> {
    let (mut lo, mut hi) = (0, count);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if x > position(mid)? {
            if mid == lo {
                break;
            }
            lo = mid;
        } else if mid == 0 || x > position(mid - 1)? {
            return Ok(mid);
        } else {
            hi = mid;
        }
    }
    Ok(-1)
}
impl super::style::TabStop {
    pub const ALIGNMENTS: [(&'static str, i32, &'static str); 5] = [
        ("ALIGN_LEFT", Self::ALIGN_LEFT, ""),
        ("ALIGN_RIGHT", Self::ALIGN_RIGHT, "right "),
        ("ALIGN_CENTER", Self::ALIGN_CENTER, "center "),
        ("ALIGN_DECIMAL", Self::ALIGN_DECIMAL, "decimal "),
        ("ALIGN_BAR", Self::ALIGN_BAR, "bar "),
    ];
    pub fn hash_code(&self) -> i32 {
        self.alignment ^ self.leader ^ ((self.position as f64 + 0.5).floor() as i32)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::style::TabStop;
    #[test]
    fn duplicates_nan_and_rounding() {
        let values = [1., 2., 2., 5.];
        for (x, expected) in [
            (0., 0),
            (1., 0),
            (2., 1),
            (2.5, 3),
            (5., 3),
            (6., -1),
            (f32::NAN, 0),
        ] {
            assert_eq!(
                first_after(4, x, |i| Ok::<_, ()>(values[i as usize])),
                Ok(expected)
            );
        }
        assert_eq!(TabStop::new(-1.5).hash_code(), -1);
        assert_eq!(TabStop::new(f32::NAN).hash_code(), 0);
    }
}
