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
    pub fn position(&self, index: usize) -> i32 {
        let (mut lo, mut hi, mut total) = (0, self.a.len(), 0i32);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if index <= mid {
                hi = mid;
            } else {
                total = total.wrapping_add(self.a[mid]);
                lo = mid + 1;
            }
        }
        total
    }
    pub fn index(&self, mut position: i32) -> usize {
        let (mut lo, mut hi) = (0, self.a.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if position < self.a[mid] {
                hi = mid;
            } else {
                position = position.wrapping_sub(self.a[mid]);
                lo = mid + 1;
            }
        }
        lo
    }
    pub fn size(&self, i: usize) -> i32 {
        self.position(i.saturating_add(1))
            .wrapping_sub(self.position(i))
    }
    pub fn set_size(&mut self, index: usize, size: i32) {
        let delta = size.wrapping_sub(self.size(index));
        let (mut lo, mut hi) = (0, self.a.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if index <= mid {
                self.a[mid] = self.a[mid].wrapping_add(delta);
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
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
