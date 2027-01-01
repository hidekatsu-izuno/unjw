//! Offset directories shared by the compiler and embedded JDK data.

// Each directory starts with a count and count+1 relative offsets.
// All indexes are little-endian. The payload format depends on the table.
#[derive(Clone, Copy)]
pub struct Directory<'a> {
    offsets: &'a [[u8; 4]],
    payload: &'a [u8],
}

impl<'a> Directory<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        let count = u32::from_le_bytes(bytes.first_chunk::<4>().copied().unwrap()) as usize;
        let (header, payload) = bytes.split_at((count + 2) * 4);
        let (_, offsets) = header.as_chunks::<4>().0.split_at(1);
        Self { offsets, payload }
    }

    pub const fn len(self) -> usize {
        self.offsets.len() - 1
    }

    pub const fn get(self, index: usize) -> &'a [u8] {
        let start = u32::from_le_bytes(self.offsets[index]) as usize;
        let end = u32::from_le_bytes(self.offsets[index + 1]) as usize;
        self.payload.split_at(end).0.split_at(start).1
    }

    pub fn text(self, index: usize) -> &'a str {
        std::str::from_utf8(self.get(index)).unwrap()
    }

    pub fn find(self, name: &str) -> Option<usize> {
        self.find_by(|item| item.cmp(name.as_bytes()))
    }

    pub fn find_by(self, compare: impl Fn(&[u8]) -> std::cmp::Ordering) -> Option<usize> {
        let (mut lo, mut hi) = (0, self.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match compare(self.get(mid)) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(mid),
            }
        }
        None
    }
}

// A little-endian count followed by count+1 offsets relative to the payload.
pub fn directory<T: AsRef<[u8]>>(items: impl ExactSizeIterator<Item = T>) -> Vec<u8> {
    let count = u32::try_from(items.len()).unwrap();
    let start = (items.len() + 2) * 4;
    let mut out = vec![0; start];
    out[..4].copy_from_slice(&count.to_le_bytes());
    for (i, item) in items.enumerate() {
        out.extend_from_slice(item.as_ref());
        let end = u32::try_from(out.len() - start).expect("data directory exceeds 4 GiB");
        let offset = 4 * (i + 2);
        out[offset..offset + 4].copy_from_slice(&end.to_le_bytes());
    }
    out
}
