//! Each midpoint holds the sum from the beginning of its interval through
//! the midpoint itself, allowing both coordinate lookups in logarithmic time.
#[derive(Default, Clone, Debug)]
pub struct SizeSequence {
    a: Vec<i32>,
}
impl SizeSequence {
    pub fn new(length: usize, value: i32) -> Self {
        Self::from_sizes(vec![value; length])
    }
    pub fn from_sizes(mut sizes: Vec<i32>) -> Self {
        fn build(a: &mut [i32]) -> i32 {
            if a.is_empty() {
                return 0;
            }
            let (left, tail) = a.split_at_mut(a.len() / 2);
            let (value, right) = tail.split_first_mut().unwrap();
            *value = value.wrapping_add(build(left));
            value.wrapping_add(build(right))
        }
        build(&mut sizes);
        Self { a: sizes }
    }
    pub fn set_sizes(&mut self, sizes: Vec<i32>) {
        *self = Self::from_sizes(sizes)
    }
    pub fn sizes(&self) -> Vec<i32> {
        fn unpack(a: &mut [i32]) -> i32 {
            if a.is_empty() {
                return 0;
            }
            let (left, tail) = a.split_at_mut(a.len() / 2);
            let (value, right) = tail.split_first_mut().unwrap();
            let total = value.wrapping_add(unpack(right));
            *value = value.wrapping_sub(unpack(left));
            total
        }
        let mut result = self.a.clone();
        unpack(&mut result);
        result
    }
    /// The VM keeps these partial sums in its own garbage-collected int array.
    pub fn into_partial_sums(self) -> Vec<i32> {
        self.a
    }
    pub fn from_partial_sums(a: Vec<i32>) -> Self {
        Self { a }
    }
    pub fn position(&self, index: usize) -> i32 {
        position(self.a.len(), index, |i| {
            Ok::<_, std::convert::Infallible>(self.a[i])
        })
        .unwrap()
    }
    pub fn index(&self, offset: i32) -> usize {
        index(self.a.len(), offset, |i| {
            Ok::<_, std::convert::Infallible>(self.a[i])
        })
        .unwrap()
    }
    pub fn size(&self, i: usize) -> i32 {
        self.position(i.saturating_add(1))
            .wrapping_sub(self.position(i))
    }
    pub fn set_size(&mut self, index: usize, size: i32) {
        let delta = size.wrapping_sub(self.size(index));
        change(self.a.len(), index, |i| {
            self.a[i] = self.a[i].wrapping_add(delta);
            Ok::<_, std::convert::Infallible>(())
        })
        .unwrap()
    }
    pub fn insert_entries(&mut self, start: usize, length: usize, value: i32) {
        let mut sizes = self.sizes();
        sizes.splice(start..start, std::iter::repeat_n(value, length));
        self.set_sizes(sizes)
    }
    pub fn remove_entries(&mut self, start: usize, length: usize) {
        let mut sizes = self.sizes();
        sizes.drain(start..start + length);
        self.set_sizes(sizes)
    }
}

pub fn position<E>(
    len: usize,
    index: usize,
    mut read: impl FnMut(usize) -> Result<i32, E>,
) -> Result<i32, E> {
    let (mut lo, mut hi, mut total) = (0, len, 0i32);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if index <= mid {
            hi = mid
        } else {
            total = total.wrapping_add(read(mid)?);
            lo = mid + 1
        }
    }
    Ok(total)
}
pub fn index<E>(
    len: usize,
    mut position: i32,
    mut read: impl FnMut(usize) -> Result<i32, E>,
) -> Result<usize, E> {
    let (mut lo, mut hi) = (0, len);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let pivot = read(mid)?;
        if position < pivot {
            hi = mid
        } else {
            position = position.wrapping_sub(pivot);
            lo = mid + 1
        }
    }
    Ok(lo)
}
pub fn change<E>(
    len: usize,
    index: usize,
    mut update: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), E> {
    let (mut lo, mut hi) = (0, len);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if index <= mid {
            update(mid)?;
            hi = mid
        } else {
            lo = mid + 1
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SequenceOp {
    Fill,
    Load,
    Sizes,
    Position,
    Index,
    Size,
    Set,
    Insert,
    Remove,
}
impl SequenceOp {
    pub fn decode(id: i32) -> Option<Self> {
        use SequenceOp::*;
        [
            Fill, Load, Sizes, Position, Index, Size, Set, Insert, Remove,
        ]
        .get(id as usize)
        .copied()
    }
}
