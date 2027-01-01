use std::ops::Range;
use wasmtime::{
    ArrayRef, ArrayRefPre, AsContext, AsContextMut, Result, Rooted, StorageType, Val, ensure,
};

pub type GuestArray = Rooted<ArrayRef>;

/// A checked byte range. The root belongs to the caller's scope. Each
/// operation borrows the underlying storage again, so a GC can move it.
pub struct GuestBytes<'a> {
    array: &'a GuestArray,
    range: Range<u32>,
}

impl<'a> GuestBytes<'a> {
    pub fn new(
        store: impl AsContext,
        array: &'a GuestArray,
        start: i32,
        length: i32,
    ) -> Result<Self> {
        ensure!(
            matches!(
                array.ty(store.as_context())?.element_type(),
                StorageType::I8
            ),
            "expected a guest byte array"
        );
        let start = u32::try_from(start)?;
        let length = u32::try_from(length)?;
        let capacity = array.len(store)?;
        ensure!(
            start <= capacity && length <= capacity - start,
            "guest byte array range is out of bounds"
        );
        Ok(Self {
            array,
            range: start..start + length,
        })
    }

    pub fn len(&self) -> usize {
        self.range.len()
    }

    pub fn is_empty(&self) -> bool {
        self.range.is_empty()
    }

    /// Borrow a checked subrange only until the next call into the guest.
    pub fn with_range<R>(
        &self,
        store: impl AsContextMut,
        offset: usize,
        length: usize,
        read: impl FnOnce(&[u8]) -> R,
    ) -> Result<R> {
        let start = self.chunk_start(offset, length)?;
        self.array.with_i8_range(store, start, length, read)
    }

    pub fn copy_to(
        &self,
        store: impl AsContextMut,
        offset: usize,
        output: &mut [u8],
    ) -> Result<()> {
        let start = self.chunk_start(offset, output.len())?;
        self.array.copy_i8_range_to_slice(store, start, output)
    }

    pub fn copy_from(&self, store: impl AsContextMut, offset: usize, input: &[u8]) -> Result<()> {
        let start = self.chunk_start(offset, input.len())?;
        self.array.copy_i8_range_from_slice(store, start, input)
    }

    fn chunk_start(&self, offset: usize, length: usize) -> Result<u32> {
        ensure!(
            offset <= self.len() && length <= self.len() - offset,
            "byte transfer exceeds the guest array range"
        );
        Ok(self.range.start + offset as u32)
    }
}

pub fn bytes_array(
    mut store: impl AsContextMut,
    template: &GuestArray,
    bytes: &[u8],
) -> Result<GuestArray> {
    let ty = template.ty(store.as_context())?;
    let allocator = ArrayRefPre::new(store.as_context_mut(), ty);
    ArrayRef::new_from_i8_slice(store, &allocator, bytes)
}

pub fn array(
    mut caller: impl AsContextMut,
    template: &GuestArray,
    values: &[Val],
) -> Result<GuestArray> {
    let ty = template.ty(caller.as_context())?;
    let allocator = ArrayRefPre::new(caller.as_context_mut(), ty);
    ArrayRef::new_fixed(caller, &allocator, values)
}

pub fn char_array(
    caller: &mut impl AsContextMut,
    template: &GuestArray,
    units: impl IntoIterator<Item = u16>,
) -> Result<GuestArray> {
    let units: Vec<u16> = units.into_iter().collect();
    char_array_from_slice(caller, template, &units)
}

pub fn char_array_from_slice(
    caller: &mut impl AsContextMut,
    template: &GuestArray,
    units: &[u16],
) -> Result<GuestArray> {
    let ty = template.ty(caller.as_context())?;
    let allocator = ArrayRefPre::new(caller.as_context_mut(), ty);
    ArrayRef::new_from_i16_slice(caller, &allocator, units)
}
