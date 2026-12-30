//! Working with GC `array` objects.

use crate::runtime::vm::VMGcRef;
use crate::store::{Asyncness, StoreId, StoreResourceLimiter};
#[cfg(feature = "async")]
use crate::vm::VMStore;
use crate::vm::{self, VMArrayRef, VMGcHeader};
use crate::{AnyRef, FieldType, StorageType};
use crate::{
    ArrayType, AsContext, AsContextMut, EqRef, GcHeapOutOfMemory, GcRefImpl, GcRootIndex, HeapType,
    OwnedRooted, RefType, Rooted, Val, ValRaw, ValType, WasmTy, bail_bug,
    prelude::*,
    store::{AutoAssertNoGc, StoreContext, StoreOpaque},
};
use core::mem::{self, MaybeUninit};
use wasmtime_environ::{GcArrayLayout, VMGcKind, VMSharedTypeIndex};

/// An allocator for a particular Wasm GC array type.
///
/// Every `ArrayRefPre` is associated with a particular [`Store`][crate::Store]
/// and a particular [`ArrayType`][crate::ArrayType].
///
/// Reusing an allocator across many allocations amortizes some per-type runtime
/// overheads inside Wasmtime. An `ArrayRefPre` is to `ArrayRef`s as an
/// `InstancePre` is to `Instance`s.
///
/// # Example
///
/// ```
/// use wasmtime::*;
///
/// # fn foo() -> Result<()> {
/// let mut config = Config::new();
/// config.wasm_function_references(true);
/// config.wasm_gc(true);
///
/// let engine = Engine::new(&config)?;
/// let mut store = Store::new(&engine, ());
///
/// // Define an array type.
/// let array_ty = ArrayType::new(
///    store.engine(),
///    FieldType::new(Mutability::Var, ValType::I32.into()),
/// );
///
/// // Create an allocator for the array type.
/// let allocator = ArrayRefPre::new(&mut store, array_ty);
///
/// {
///     let mut scope = RootScope::new(&mut store);
///
///     // Allocate a bunch of instances of our array type using the same
///     // allocator! This is faster than creating a new allocator for each
///     // instance we want to allocate.
///     for i in 0..10 {
///         let len = 42;
///         let elem = Val::I32(36);
///         ArrayRef::new(&mut scope, &allocator, &elem, len)?;
///     }
/// }
/// # Ok(())
/// # }
/// # let _ = foo();
/// ```
pub struct ArrayRefPre {
    store_id: StoreId,
    ty: ArrayType,
}

impl ArrayRefPre {
    /// Create a new `ArrayRefPre` that is associated with the given store
    /// and type.
    ///
    /// # Panics
    ///
    /// Panics if `ty` was not created with the same
    /// [`Engine`](crate::Engine) as `store`.
    pub fn new(mut store: impl AsContextMut, ty: ArrayType) -> Self {
        Self::_new(store.as_context_mut().0, ty)
    }

    pub(crate) fn _new(store: &mut StoreOpaque, ty: ArrayType) -> Self {
        store.insert_gc_host_alloc_type(ty.registered_type().clone());
        let store_id = store.id();
        ArrayRefPre { store_id, ty }
    }

    /// Whether this allocator creates arrays with the exact runtime type of
    /// `template` in this store. A subtype match is not sufficient for cloning.
    pub fn matches_array(&self, store: impl AsContext, template: &ArrayRef) -> Result<bool> {
        let store = store.as_context().0;
        Ok(self.store_id == store.id()
            && template.comes_from_same_store(store)
            && self.type_index() == template.type_index(store)?)
    }

    pub(crate) fn layout(&self) -> &GcArrayLayout {
        self.ty
            .registered_type()
            .layout()
            .expect("array types have a layout")
            .unwrap_array()
    }

    pub(crate) fn type_index(&self) -> VMSharedTypeIndex {
        self.ty.registered_type().index()
    }
}

/// A reference to a GC-managed `array` instance.
///
/// WebAssembly `array`s are a sequence of elements of some homogeneous
/// type. The elements length is determined at allocation time — two instances
/// of the same array type may have different lengths — but, once allocated, an
/// array's length can never be resized. An array's elements are mutable or
/// constant, depending on the array's type. This determines whether any array
/// element can be assigned a new value or not. Each element is either an
/// unpacked [`Val`][crate::Val] or a packed 8-/16-bit integer. Array elements
/// are dynamically accessed via indexing; out-of-bounds accesses result in
/// traps.
///
/// Like all WebAssembly references, these are opaque and unforgeable to Wasm:
/// they cannot be faked and Wasm cannot, for example, cast the integer
/// `0x12345678` into a reference, pretend it is a valid `arrayref`, and trick
/// the host into dereferencing it and segfaulting or worse.
///
/// Note that you can also use `Rooted<ArrayRef>` and `OwnedRooted<ArrayRef>`
/// as a type parameter with [`Func::typed`][crate::Func::typed]- and
/// [`Func::wrap`][crate::Func::wrap]-style APIs.
///
/// # Example
///
/// ```
/// use wasmtime::*;
///
/// # fn foo() -> Result<()> {
/// let mut config = Config::new();
/// config.wasm_function_references(true);
/// config.wasm_gc(true);
///
/// let engine = Engine::new(&config)?;
/// let mut store = Store::new(&engine, ());
///
/// // Define the type for an array of `i32`s.
/// let array_ty = ArrayType::new(
///    store.engine(),
///    FieldType::new(Mutability::Var, ValType::I32.into()),
/// );
///
/// // Create an allocator for the array type.
/// let allocator = ArrayRefPre::new(&mut store, array_ty);
///
/// {
///     let mut scope = RootScope::new(&mut store);
///
///     // Allocate an instance of the array type.
///     let len = 36;
///     let elem = Val::I32(42);
///     let my_array = match ArrayRef::new(&mut scope, &allocator, &elem, len) {
///         Ok(s) => s,
///         Err(e) => match e.downcast::<GcHeapOutOfMemory<()>>() {
///             // If the heap is out of memory, then do a GC to free up some
///             // space and try again.
///             Ok(oom) => {
///                 // Do a GC! Note: in an async context, you'd want to do
///                 // `scope.as_context_mut().gc_async().await`.
///                 scope.as_context_mut().gc(Some(&oom))?;
///
///                 // Try again. If the GC heap is still out of memory, then we
///                 // weren't able to free up resources for this allocation, so
///                 // propagate the error.
///                 ArrayRef::new(&mut scope, &allocator, &elem, len)?
///             }
///             // Propagate any other kind of error.
///             Err(e) => return Err(e),
///         }
///     };
///
///     // That instance's elements should have the initial value.
///     for i in 0..len {
///         let val = my_array.get(&mut scope, i)?.unwrap_i32();
///         assert_eq!(val, 42);
///     }
///
///     // We can set an element to a new value because the type was defined with
///     // mutable elements (as opposed to const).
///     my_array.set(&mut scope, 3, Val::I32(1234))?;
///     let new_val = my_array.get(&mut scope, 3)?.unwrap_i32();
///     assert_eq!(new_val, 1234);
/// }
/// # Ok(())
/// # }
/// # foo().unwrap();
/// ```
#[derive(Debug)]
#[repr(transparent)]
pub struct ArrayRef {
    pub(super) inner: GcRootIndex,
}

unsafe impl GcRefImpl for ArrayRef {
    fn transmute_ref(index: &GcRootIndex) -> &Self {
        // Safety: `ArrayRef` is a newtype of a `GcRootIndex`.
        let me: &Self = unsafe { mem::transmute(index) };

        // Assert we really are just a newtype of a `GcRootIndex`.
        assert!(matches!(
            me,
            Self {
                inner: GcRootIndex { .. },
            }
        ));

        me
    }
}

impl Rooted<ArrayRef> {
    /// Upcast this `arrayref` into an `anyref`.
    #[inline]
    pub fn to_anyref(self) -> Rooted<AnyRef> {
        self.unchecked_cast()
    }

    /// Upcast this `arrayref` into an `eqref`.
    #[inline]
    pub fn to_eqref(self) -> Rooted<EqRef> {
        self.unchecked_cast()
    }
}

impl OwnedRooted<ArrayRef> {
    /// Upcast this `arrayref` into an `anyref`.
    #[inline]
    pub fn to_anyref(self) -> OwnedRooted<AnyRef> {
        self.unchecked_cast()
    }

    /// Upcast this `arrayref` into an `eqref`.
    #[inline]
    pub fn to_eqref(self) -> OwnedRooted<EqRef> {
        self.unchecked_cast()
    }
}

/// An iterator for elements in `ArrayRef::new[_async].
///
/// NB: We can't use `iter::repeat(elem).take(len)` because that doesn't
/// implement `ExactSizeIterator`.
#[derive(Clone)]
struct RepeatN<'a>(&'a Val, u32);

impl<'a> Iterator for RepeatN<'a> {
    type Item = &'a Val;

    fn next(&mut self) -> Option<Self::Item> {
        if self.1 == 0 {
            None
        } else {
            self.1 -= 1;
            Some(self.0)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
}

impl ExactSizeIterator for RepeatN<'_> {
    fn len(&self) -> usize {
        usize::try_from(self.1).unwrap()
    }
}

// Only numeric, non-reference fields may bypass the GC write barrier.
#[derive(Clone, Copy)]
enum PackedSlice<'a> {
    I8(&'a [u8]),
    I8Fill { byte: u8, len: u32 },
    I16(&'a [u16]),
    IndexLe(&'a [u8]),
}

fn write_i16(dst: &mut [u8], src: &[u16]) {
    let (words, tail) = dst.as_chunks_mut::<2>();
    debug_assert!(tail.is_empty() && words.len() == src.len());
    for (word, unit) in words.iter_mut().zip(src) {
        *word = unit.to_le_bytes();
    }
}

macro_rules! numeric_range {
    ($read:ident, $write:ident, $ty:ty, $storage:expr) => {
        /// Copy numeric elements starting at an element index. Checks the exact
        /// storage type, root and bounds before reading any elements.
        pub fn $read(
            &self,
            mut store: impl AsContextMut,
            start: u32,
            dst: &mut [$ty],
        ) -> Result<()> {
            let mut store = AutoAssertNoGc::new(store.as_context_mut().0);
            let (array, offset, size) =
                self.numeric_range(&store, start, dst.len(), false, $storage)?;
            let bytes = store
                .require_gc_store_mut()?
                .gc_object_data(array.as_gc_ref())?
                .slice(offset, size)?;
            let (words, tail) = bytes.as_chunks::<{ mem::size_of::<$ty>() }>();
            debug_assert!(tail.is_empty() && words.len() == dst.len());
            for (unit, word) in dst.iter_mut().zip(words) {
                *unit = <$ty>::from_le_bytes(*word);
            }
            Ok(())
        }

        /// Copy into a mutable numeric array starting at an element index.
        /// Checks the exact storage type, root and bounds before writing.
        pub fn $write(
            &self,
            mut store: impl AsContextMut,
            start: u32,
            src: &[$ty],
        ) -> Result<()> {
            let mut store = AutoAssertNoGc::new(store.as_context_mut().0);
            let (array, offset, size) =
                self.numeric_range(&store, start, src.len(), true, $storage)?;
            let bytes = store
                .require_gc_store_mut()?
                .gc_object_data_mut(array.as_gc_ref())?
                .slice_mut(offset, size)?;
            let (words, tail) = bytes.as_chunks_mut::<{ mem::size_of::<$ty>() }>();
            debug_assert!(tail.is_empty() && words.len() == src.len());
            for (word, unit) in words.iter_mut().zip(src) {
                *word = unit.to_le_bytes();
            }
            Ok(())
        }
    };
}

impl ArrayRef {
    /// Allocate a new `array` of the given length, with every element
    /// initialized to `elem`.
    ///
    /// For example, `ArrayRef::new(ctx, pre, &Val::I64(9), 3)` allocates the
    /// array `[9, 9, 9]`.
    ///
    /// This is similar to the `array.new` instruction.
    ///
    /// # Automatic Garbage Collection
    ///
    /// If the GC heap is at capacity, and there isn't room for allocating this
    /// new array, then this method will automatically trigger a synchronous
    /// collection in an attempt to free up space in the GC heap.
    ///
    /// # Errors
    ///
    /// If the given `elem` value's type does not match the `allocator`'s array
    /// type's element type, an error is returned.
    ///
    /// If the `elem` value holds a GC reference that is not rooted, an error is
    /// returned, since allocating may collect garbage; see
    /// [`Val::ensure_rooted`].
    ///
    /// If the allocation cannot be satisfied because the GC heap is currently
    /// out of memory, then a [`GcHeapOutOfMemory<()>`][crate::GcHeapOutOfMemory]
    /// error is returned. The allocation might succeed on a second attempt if
    /// you drop some rooted GC references and try again.
    ///
    /// If `store` is configured with a
    /// [`ResourceLimiterAsync`](crate::ResourceLimiterAsync) then an error will
    /// be returned because [`ArrayRef::new_async`] should be used instead.
    ///
    /// # Panics
    ///
    /// Panics if either the allocator or the `elem` value is not associated
    /// with the given store.
    pub fn new(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elem: &Val,
        len: u32,
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store
            .as_context_mut()
            .0
            .validate_sync_resource_limiter_and_store_opaque()?;
        vm::assert_ready(Self::_new_async(
            store,
            limiter.as_mut(),
            allocator,
            elem,
            len,
            Asyncness::No,
        ))
    }

    /// Asynchronously allocate a new `array` of the given length, with every
    /// element initialized to `elem`.
    ///
    /// For example, `ArrayRef::new(ctx, pre, &Val::I64(9), 3)` allocates the
    /// array `[9, 9, 9]`.
    ///
    /// This is similar to the `array.new` instruction.
    ///
    /// # Automatic Garbage Collection
    ///
    /// If the GC heap is at capacity, and there isn't room for allocating this
    /// new array, then this method will automatically trigger a asynchronous
    /// collection in an attempt to free up space in the GC heap.
    ///
    /// # Errors
    ///
    /// If the given `elem` value's type does not match the `allocator`'s array
    /// type's element type, an error is returned.
    ///
    /// If the `elem` value holds a GC reference that is not rooted, an error is
    /// returned, since allocating may collect garbage; see
    /// [`Val::ensure_rooted`].
    ///
    /// If the allocation cannot be satisfied because the GC heap is currently
    /// out of memory, then a [`GcHeapOutOfMemory<()>`][crate::GcHeapOutOfMemory]
    /// error is returned. The allocation might succeed on a second attempt if
    /// you drop some rooted GC references and try again.
    ///
    /// # Panics
    ///
    /// Panics if your engine is not configured for async; use
    /// [`ArrayRef::new_async`][crate::ArrayRef::new_async] to perform
    /// synchronous allocation instead.
    ///
    /// Panics if either the allocator or the `elem` value is not associated
    /// with the given store.
    #[cfg(feature = "async")]
    pub async fn new_async(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elem: &Val,
        len: u32,
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store.as_context_mut().0.resource_limiter_and_store_opaque();
        Self::_new_async(
            store,
            limiter.as_mut(),
            allocator,
            elem,
            len,
            Asyncness::Yes,
        )
        .await
    }

    pub(crate) async fn _new_async(
        store: &mut StoreOpaque,
        limiter: Option<&mut StoreResourceLimiter<'_>>,
        allocator: &ArrayRefPre,
        elem: &Val,
        len: u32,
        asyncness: Asyncness,
    ) -> Result<Rooted<ArrayRef>> {
        // Allocation may collect garbage, so the element must be rooted.
        elem.validate_rooted().context("unrooted element value")?;
        store
            .retry_after_gc_async(limiter, (), asyncness, |store, ()| {
                // Packed i8 fields store the low byte of an i32. A repeated
                // value needs one type check and no per-element GC barriers.
                if let Val::I32(value) = *elem
                    && allocator.ty.element_type().is_i8()
                {
                    return Self::new_from_packed_slice_inner(
                        store,
                        allocator,
                        PackedSlice::I8Fill {
                            byte: value.to_le_bytes()[0],
                            len,
                        },
                    );
                }
                Self::new_from_iter(store, allocator, RepeatN(elem, len))
            })
            .await
    }

    /// Allocate a new array of the given elements.
    ///
    /// Does not attempt a GC on OOM; leaves that to callers.
    fn new_from_iter<'a>(
        store: &mut StoreOpaque,
        allocator: &ArrayRefPre,
        elems: impl Clone + ExactSizeIterator<Item = &'a Val>,
    ) -> Result<Rooted<ArrayRef>> {
        assert_eq!(
            store.id(),
            allocator.store_id,
            "attempted to use a `ArrayRefPre` with the wrong store"
        );

        let len = u32::try_from(elems.len())?;

        // Allocate the array.
        let arrayref = store
            .require_gc_store_mut()?
            .alloc_uninit_array(allocator.type_index(), len, allocator.layout())
            .context("unrecoverable error when allocating new `arrayref`")?
            .map_err(|n| GcHeapOutOfMemory::new((), n))?;

        // From this point on, if we get any errors, then the array is not
        // fully initialized, so we need to eagerly deallocate it before the
        // next GC where the collector might try to interpret one of the
        // uninitialized fields as a GC reference.
        let mut store = AutoAssertNoGc::new(store);
        match (|| {
            // Type check the elements here, rather than before allocating, so
            // that oversized arrays fail without visiting every element.
            for elem in elems.clone() {
                elem.ensure_matches_ty(&store, allocator.ty.element_type().unpack())
                    .context("element type mismatch")?;
            }

            let elem_ty = allocator.ty.element_type();
            for (i, elem) in elems.enumerate() {
                let i = u32::try_from(i)?;
                debug_assert!(i < len);
                arrayref.initialize_elem(&mut store, allocator.layout(), &elem_ty, i, *elem)?;
            }
            Ok(())
        })() {
            Ok(()) => Ok(Rooted::new(&mut store, arrayref.into())),
            Err(e) => {
                store
                    .require_gc_store_mut()?
                    .dealloc_uninit_array(arrayref)?;
                Err(e)
            }
        }
    }

    /// Synchronously allocate a new `array` containing the given elements.
    ///
    /// For example, `ArrayRef::new_fixed(ctx, pre, &[Val::I64(4), Val::I64(5),
    /// Val::I64(6)])` allocates the array `[4, 5, 6]`.
    ///
    /// This is similar to the `array.new_fixed` instruction.
    ///
    /// # Automatic Garbage Collection
    ///
    /// If the GC heap is at capacity, and there isn't room for allocating this
    /// new array, then this method will automatically trigger a synchronous
    /// collection in an attempt to free up space in the GC heap.
    ///
    /// # Errors
    ///
    /// If any of the `elems` values' type does not match the `allocator`'s
    /// array type's element type, an error is returned.
    ///
    /// If any of the `elems` values holds a GC reference that is not rooted, an error is
    /// returned, since allocating may collect garbage; see
    /// [`Val::ensure_rooted`].
    ///
    /// If the allocation cannot be satisfied because the GC heap is currently
    /// out of memory, then a [`GcHeapOutOfMemory<()>`][crate::GcHeapOutOfMemory]
    /// error is returned. The allocation might succeed on a second attempt if
    /// you drop some rooted GC references and try again.
    ///
    /// If `store` is configured with a
    /// [`ResourceLimiterAsync`](crate::ResourceLimiterAsync) then an error
    /// will be returned because [`ArrayRef::new_fixed_async`] should be used
    /// instead.
    ///
    /// # Panics
    ///
    /// Panics if the allocator or any of the `elems` values are not associated
    /// with the given store.
    pub fn new_fixed(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elems: &[Val],
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store
            .as_context_mut()
            .0
            .validate_sync_resource_limiter_and_store_opaque()?;
        vm::assert_ready(Self::_new_fixed_async(
            store,
            limiter.as_mut(),
            allocator,
            elems,
            Asyncness::No,
        ))
    }

    /// Asynchronously allocate a new `array` containing the given elements.
    ///
    /// For example, `ArrayRef::new_fixed_async(ctx, pre, &[Val::I64(4),
    /// Val::I64(5), Val::I64(6)])` allocates the array `[4, 5, 6]`.
    ///
    /// This is similar to the `array.new_fixed` instruction.
    ///
    /// If your engine is not configured for async, use
    /// [`ArrayRef::new_fixed`][crate::ArrayRef::new_fixed] to perform
    /// synchronous allocation.
    ///
    /// # Automatic Garbage Collection
    ///
    /// If the GC heap is at capacity, and there isn't room for allocating this
    /// new array, then this method will automatically trigger a synchronous
    /// collection in an attempt to free up space in the GC heap.
    ///
    /// # Errors
    ///
    /// If any of the `elems` values' type does not match the `allocator`'s
    /// array type's element type, an error is returned.
    ///
    /// If any of the `elems` values holds a GC reference that is not rooted, an error is
    /// returned, since allocating may collect garbage; see
    /// [`Val::ensure_rooted`].
    ///
    /// If the allocation cannot be satisfied because the GC heap is currently
    /// out of memory, then a [`GcHeapOutOfMemory<()>`][crate::GcHeapOutOfMemory]
    /// error is returned. The allocation might succeed on a second attempt if
    /// you drop some rooted GC references and try again.
    ///
    /// # Panics
    ///
    /// Panics if the `store` is not configured for async; use
    /// [`ArrayRef::new_fixed`][crate::ArrayRef::new_fixed] to perform
    /// synchronous allocation instead.
    ///
    /// Panics if the allocator or any of the `elems` values are not associated
    /// with the given store.
    #[cfg(feature = "async")]
    pub async fn new_fixed_async(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elems: &[Val],
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store.as_context_mut().0.resource_limiter_and_store_opaque();
        Self::_new_fixed_async(store, limiter.as_mut(), allocator, elems, Asyncness::Yes).await
    }

    pub(crate) async fn _new_fixed_async(
        store: &mut StoreOpaque,
        limiter: Option<&mut StoreResourceLimiter<'_>>,
        allocator: &ArrayRefPre,
        elems: &[Val],
        asyncness: Asyncness,
    ) -> Result<Rooted<ArrayRef>> {
        // Allocation may collect garbage, so the elements must be rooted.
        for elem in elems {
            elem.validate_rooted().context("unrooted element value")?;
        }
        store
            .retry_after_gc_async(limiter, (), asyncness, |store, ()| {
                Self::new_from_iter(store, allocator, elems.iter())
            })
            .await
    }

    /// Synchronously allocate a new `i8` array initialized from the given bytes.
    ///
    /// Unlike [`ArrayRef::new_fixed`], which initializes the array one [`Val`]
    /// at a time, the element body is filled with a single `memcpy`. The bytes
    /// are passed as `u8`; their signedness is only observed at read time (e.g.
    /// `array.get_s` vs `array.get_u`).
    ///
    /// # Automatic Garbage Collection
    ///
    /// If the GC heap is at capacity, and there isn't room for allocating this
    /// new array, then this method will automatically trigger a synchronous
    /// collection in an attempt to free up space in the GC heap.
    ///
    /// # Errors
    ///
    /// If the `allocator`'s array type does not have `i8` elements, an error is
    /// returned.
    ///
    /// If the allocation cannot be satisfied because the GC heap is currently
    /// out of memory, then a [`GcHeapOutOfMemory<()>`][crate::GcHeapOutOfMemory]
    /// error is returned. The allocation might succeed on a second attempt if
    /// you drop some rooted GC references and try again.
    ///
    /// If `store` is configured with a
    /// [`ResourceLimiterAsync`](crate::ResourceLimiterAsync) then an error will
    /// be returned because [`ArrayRef::new_from_i8_slice_async`] should be used
    /// instead.
    ///
    /// # Panics
    ///
    /// Panics if the allocator is not associated with the given store.
    pub fn new_from_i8_slice(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elems: &[u8],
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store
            .as_context_mut()
            .0
            .validate_sync_resource_limiter_and_store_opaque()?;
        vm::assert_ready(Self::_new_from_i8_slice_async(
            store,
            limiter.as_mut(),
            allocator,
            elems,
            Asyncness::No,
        ))
    }

    /// Asynchronously allocate a new `i8` array initialized from the given
    /// bytes.
    ///
    /// This is the `async` equivalent of [`ArrayRef::new_from_i8_slice`]; see
    /// that method for details. If your engine is not configured for async, use
    /// [`ArrayRef::new_from_i8_slice`] to perform synchronous allocation.
    ///
    /// # Automatic Garbage Collection
    ///
    /// If the GC heap is at capacity, and there isn't room for allocating this
    /// new array, then this method will automatically trigger an asynchronous
    /// collection in an attempt to free up space in the GC heap.
    ///
    /// # Errors
    ///
    /// If the `allocator`'s array type does not have `i8` elements, an error is
    /// returned.
    ///
    /// If the allocation cannot be satisfied because the GC heap is currently
    /// out of memory, then a [`GcHeapOutOfMemory<()>`][crate::GcHeapOutOfMemory]
    /// error is returned. The allocation might succeed on a second attempt if
    /// you drop some rooted GC references and try again.
    ///
    /// # Panics
    ///
    /// Panics if the `store` is not configured for async; use
    /// [`ArrayRef::new_from_i8_slice`] to perform synchronous allocation
    /// instead.
    ///
    /// Panics if the allocator is not associated with the given store.
    #[cfg(feature = "async")]
    pub async fn new_from_i8_slice_async(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elems: &[u8],
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store.as_context_mut().0.resource_limiter_and_store_opaque();
        Self::_new_from_i8_slice_async(store, limiter.as_mut(), allocator, elems, Asyncness::Yes)
            .await
    }

    pub(crate) async fn _new_from_i8_slice_async(
        store: &mut StoreOpaque,
        limiter: Option<&mut StoreResourceLimiter<'_>>,
        allocator: &ArrayRefPre,
        elems: &[u8],
        asyncness: Asyncness,
    ) -> Result<Rooted<ArrayRef>> {
        store
            .retry_after_gc_async(limiter, (), asyncness, |store, ()| {
                Self::new_from_packed_slice_inner(store, allocator, PackedSlice::I8(elems))
            })
            .await
    }

    /// Allocate an `i16` array from raw 16-bit elements, without converting
    /// them to scalar values. Immutable arrays can also be initialized here.
    /// Returns an error for a non-i16 allocator or an oversized allocation.
    /// Panics if the allocator belongs to another store.
    pub fn new_from_i16_slice(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        elems: &[u16],
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store
            .as_context_mut()
            .0
            .validate_sync_resource_limiter_and_store_opaque()?;
        vm::assert_ready(store.retry_after_gc_async(
            limiter.as_mut(),
            (),
            Asyncness::No,
            |store, ()| {
                Self::new_from_packed_slice_inner(store, allocator, PackedSlice::I16(elems))
            },
        ))
    }

    /// Initialize a numeric i16 or i32 array from little-endian Wasm data.
    /// Rejects reference arrays and partial elements before allocation.
    pub fn new_from_index_le(
        mut store: impl AsContextMut,
        allocator: &ArrayRefPre,
        bytes: &[u8],
    ) -> Result<Rooted<ArrayRef>> {
        let (mut limiter, store) = store
            .as_context_mut()
            .0
            .validate_sync_resource_limiter_and_store_opaque()?;
        vm::assert_ready(store.retry_after_gc_async(
            limiter.as_mut(),
            (),
            Asyncness::No,
            |store, ()| {
                Self::new_from_packed_slice_inner(store, allocator, PackedSlice::IndexLe(bytes))
            },
        ))
    }

    // Does not attempt a GC on OOM; the caller owns the retry.
    fn new_from_packed_slice_inner(
        store: &mut StoreOpaque,
        allocator: &ArrayRefPre,
        elems: PackedSlice<'_>,
    ) -> Result<Rooted<ArrayRef>> {
        assert_eq!(
            store.id(),
            allocator.store_id,
            "attempted to use a `ArrayRefPre` with the wrong store"
        );

        let elem_ty = allocator.ty.element_type();
        let (len, width) = match elems {
            PackedSlice::IndexLe(bytes) => {
                let width = match elem_ty {
                    crate::StorageType::I16 => 2,
                    crate::StorageType::ValType(ValType::I32) => 4,
                    _ => crate::bail!("index array must have i16 or i32 elements"),
                };
                ensure!(bytes.len() % width == 0, "partial index element");
                (bytes.len() / width, width as u32)
            }
            PackedSlice::I8(bytes) => {
                ensure!(elem_ty.is_i8(), "array elements must be i8");
                (bytes.len(), 1)
            }
            PackedSlice::I8Fill { len, .. } => {
                ensure!(elem_ty.is_i8(), "array elements must be i8");
                (usize::try_from(len)?, 1)
            }
            PackedSlice::I16(units) => {
                ensure!(elem_ty.is_i16(), "array elements must be i16");
                (units.len(), 2)
            }
        };
        let len = u32::try_from(len)?;
        let size = len
            .checked_mul(width)
            .context("array byte size overflows")?;
        let layout = allocator.layout();
        layout
            .base_size
            .checked_add(size)
            .context("array size overflows")?;

        let arrayref = store
            .require_gc_store_mut()?
            .alloc_uninit_array(allocator.type_index(), len, layout)
            .context("unrecoverable error when allocating new `arrayref`")?
            .map_err(|n| GcHeapOutOfMemory::new((), n))?;

        // If the copy failed then the array is not fully initialized, so we
        // must eagerly deallocate it before the next GC.
        let mut store = AutoAssertNoGc::new(store);
        match (|| {
            let dst = store
                .require_gc_store_mut()?
                .gc_object_data_mut(arrayref.as_gc_ref())?
                .slice_mut(layout.base_size, size)?;
            match elems {
                PackedSlice::I8(bytes) | PackedSlice::IndexLe(bytes) => dst.copy_from_slice(bytes),
                PackedSlice::I8Fill { byte, .. } => dst.fill(byte),
                PackedSlice::I16(units) => write_i16(dst, units),
            }
            Ok(())
        })() {
            Ok(()) => Ok(Rooted::new(&mut store, arrayref.into())),
            Err(e) => {
                store
                    .require_gc_store_mut()?
                    .dealloc_uninit_array(arrayref)?;
                Err(e)
            }
        }
    }

    /// Copy this `i8` array's elements into the given byte slice.
    ///
    /// Unlike [`ArrayRef::get`], which decodes each element through a [`Val`],
    /// the whole element body is copied into `dst` with a single `memcpy`. The
    /// `i8` elements are read out as raw `u8` bytes.
    ///
    /// # Errors
    ///
    /// If this array does not have `i8` elements, an error is returned.
    ///
    /// If `dst`'s length does not equal this array's length, an error is
    /// returned.
    ///
    /// Returns an error if this reference has been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if this reference is associated with a different store.
    pub fn copy_to_i8_slice(&self, mut store: impl AsContextMut, dst: &mut [u8]) -> Result<()> {
        let len = self.len(store.as_context())? as usize;
        ensure!(
            dst.len() == len,
            "destination slice length is {} but the array length is {len}",
            dst.len(),
        );
        self.copy_i8_range_to_slice(store.as_context_mut(), 0, dst)
    }

    /// Copy an `i8` array range, starting at `start`, into `dst`.
    ///
    /// Returns an error for an unrooted reference, non-`i8` elements, or an
    /// out-of-bounds range. Panics for a reference associated with another store.
    pub fn copy_i8_range_to_slice(
        &self,
        store: impl AsContextMut,
        start: u32,
        dst: &mut [u8],
    ) -> Result<()> {
        self.with_i8_range(store, start, dst.len(), |bytes| dst.copy_from_slice(bytes))
    }

    /// Mutate an i8 range without copying it. The store stays exclusively
    /// borrowed and GC is disabled for the duration of the callback.
    ///
    /// Checks the root, element type, mutability and bounds before calling
    /// `write`. Panics for a reference associated with another store.
    pub fn with_i8_range_mut<R>(
        &self,
        mut store: impl AsContextMut,
        start: u32,
        len: usize,
        write: impl FnOnce(&mut [u8]) -> R,
    ) -> Result<R> {
        let mut store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (array, offset, count) = self.numeric_range(&store, start, len, true, StorageType::I8)?;
        let data = store
            .require_gc_store_mut()?
            .gc_object_data_mut(array.as_gc_ref())?;
        Ok(write(data.slice_mut(offset, count)?))
    }

    /// Read an `i8` array range without copying it. The store stays exclusively
    /// borrowed and GC is disabled for the duration of the callback.
    ///
    /// Returns an error for an unrooted reference, non-`i8` elements, or an
    /// out-of-bounds range. Panics for a reference associated with another store.
    pub fn with_i8_range<R>(
        &self,
        mut store: impl AsContextMut,
        start: u32,
        len: usize,
        read: impl FnOnce(&[u8]) -> R,
    ) -> Result<R> {
        let mut store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (array, offset, count) = self.numeric_range(&store, start, len, false, StorageType::I8)?;
        let data = store
            .require_gc_store_mut()?
            .gc_object_data(array.as_gc_ref())?;
        Ok(read(data.slice(offset, count)?))
    }

    /// Read packed i16 elements while the store is exclusively borrowed and
    /// GC is disabled. Uses a temporary copy only for unaligned or big-endian
    /// storage. Checks the root, element type and range before calling `read`.
    pub fn with_i16_range<R>(
        &self,
        store: impl AsContextMut,
        start: u32,
        len: usize,
        read: impl FnOnce(&[u16]) -> R,
    ) -> Result<R> {
        self.with_i16_range_and_data(store, start, len, |units, _| read(units))
    }

    /// Read packed i16 elements while mutating the disjoint host state.
    /// The callback has no Store handle and cannot retain the guest slice.
    /// Bounds, type and lifetime checks are the same as [`Self::with_i16_range`].
    pub fn with_i16_range_and_data<T: 'static, R>(
        &self,
        mut store: impl AsContextMut<Data = T>,
        start: u32,
        len: usize,
        read: impl FnOnce(&[u16], &mut T) -> R,
    ) -> Result<R> {
        let (data, opaque) = store.as_context_mut().0.data_and_opaque_mut();
        let store = AutoAssertNoGc::new(opaque);
        let (array, offset, size) =
            self.numeric_range(&store, start, len, false, StorageType::I16)?;
        let bytes = store
            .require_gc_store()?
            .gc_object_data(array.as_gc_ref())?
            .slice(offset, size)?;
        #[cfg(target_endian = "little")]
        if let Ok(units) = bytemuck::try_cast_slice(bytes) {
            return Ok(read(units, data));
        }
        let mut units = Vec::new();
        units.try_reserve_exact(len).context("copying packed i16 elements")?;
        units.extend(bytes.as_chunks::<2>().0.iter().copied().map(u16::from_le_bytes));
        Ok(read(&units, data))
    }

    /// Read a packed numeric array range as raw little-endian bytes without
    /// copying it. The store stays exclusively borrowed and GC is disabled for
    /// the duration of the callback.
    ///
    /// Returns an error for an unrooted reference, mismatched element storage
    /// type, or an out-of-bounds range. Panics for a reference associated with
    /// another store.
    pub fn with_numeric_bytes<R>(
        &self,
        mut store: impl AsContextMut,
        start: u32,
        len: usize,
        expected: StorageType,
        read: impl FnOnce(&[u8]) -> R,
    ) -> Result<R> {
        let store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (array, offset, size) = self.numeric_range(&store, start, len, false, expected)?;
        let data = store
            .require_gc_store()?
            .gc_object_data(array.as_gc_ref())?;
        Ok(read(data.slice(offset, size)?))
    }

    /// Read two packed numeric array ranges of the same storage type as raw
    /// little-endian bytes simultaneously without copying either array.
    /// The store stays exclusively borrowed and GC is disabled for the
    /// duration of the callback.
    ///
    /// Returns an error for an unrooted reference, mismatched element storage
    /// type, or an out-of-bounds range. Panics for a reference associated with
    /// another store.
    pub fn with_two_numeric_ranges<R>(
        left: &Self,
        left_start: u32,
        left_len: usize,
        right: &Self,
        right_start: u32,
        right_len: usize,
        expected: StorageType,
        mut store: impl AsContextMut,
        read: impl FnOnce(&[u8], &[u8]) -> R,
    ) -> Result<R> {
        let store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (left_array, left_offset, left_size) =
            left.numeric_range(&store, left_start, left_len, false, expected.clone())?;
        let (right_array, right_offset, right_size) =
            right.numeric_range(&store, right_start, right_len, false, expected)?;
        let gc_store = store.require_gc_store()?;
        let left_bytes = gc_store
            .gc_object_data(left_array.as_gc_ref())?
            .slice(left_offset, left_size)?;
        let right_bytes = gc_store
            .gc_object_data(right_array.as_gc_ref())?
            .slice(right_offset, right_size)?;
        Ok(read(left_bytes, right_bytes))
    }

    /// Copy raw little-endian bytes from a numeric array range into `dst`.
    /// Checks the exact storage type, root, and bounds before copying.
    pub fn copy_numeric_bytes_to_slice(
        &self,
        mut store: impl AsContextMut,
        start: u32,
        count: usize,
        expected: StorageType,
        dst: &mut [u8],
    ) -> Result<()> {
        let store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (array, offset, size) = self.numeric_range(&store, start, count, false, expected)?;
        ensure!(
            dst.len() == size as usize,
            "destination byte slice length {} does not match range byte length {size}",
            dst.len()
        );
        let bytes = store
            .require_gc_store()?
            .gc_object_data(array.as_gc_ref())?
            .slice(offset, size)?;
        dst.copy_from_slice(bytes);
        Ok(())
    }

    /// Copy raw little-endian bytes from `src` into a mutable numeric array range.
    /// Checks the exact storage type, root, mutability, and bounds before copying.
    pub fn copy_numeric_bytes_from_slice(
        &self,
        mut store: impl AsContextMut,
        start: u32,
        count: usize,
        expected: StorageType,
        src: &[u8],
    ) -> Result<()> {
        let mut store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (array, offset, size) = self.numeric_range(&store, start, count, true, expected)?;
        ensure!(
            src.len() == size as usize,
            "source byte slice length {} does not match range byte length {size}",
            src.len()
        );
        store
            .require_gc_store_mut()?
            .gc_object_data_mut(array.as_gc_ref())?
            .copy_from_slice(offset, src)
    }

    /// Copy `src` into a mutable `i8` array range, starting at `start`.
    ///
    /// Returns an error for an unrooted reference, immutable or non-`i8`
    /// elements, or an out-of-bounds range. Panics for a reference associated
    /// with another store.
    pub fn copy_i8_range_from_slice(
        &self,
        mut store: impl AsContextMut,
        start: u32,
        src: &[u8],
    ) -> Result<()> {
        let mut store = AutoAssertNoGc::new(store.as_context_mut().0);
        let (array, offset, _) = self.numeric_range(&store, start, src.len(), true, StorageType::I8)?;
        store
            .require_gc_store_mut()?
            .gc_object_data_mut(array.as_gc_ref())?
            .copy_from_slice(offset, src)
    }

    numeric_range!(
        copy_i16_range_to_slice,
        copy_i16_range_from_slice,
        u16,
        StorageType::I16
    );
    numeric_range!(
        copy_i32_range_to_slice,
        copy_i32_range_from_slice,
        i32,
        StorageType::ValType(ValType::I32)
    );
    numeric_range!(
        copy_i64_range_to_slice,
        copy_i64_range_from_slice,
        i64,
        StorageType::ValType(ValType::I64)
    );
    numeric_range!(
        copy_f32_range_to_slice,
        copy_f32_range_from_slice,
        f32,
        StorageType::ValType(ValType::F32)
    );
    numeric_range!(
        copy_f64_range_to_slice,
        copy_f64_range_from_slice,
        f64,
        StorageType::ValType(ValType::F64)
    );

    /// Borrow a packed i8 or i16 array range and disjoint host state without GC.
    /// The callback receives the actual storage type and little-endian bytes.
    /// Rejects other element types and out-of-bounds ranges before borrowing.
    pub fn with_packed_bytes_and_data<T: 'static, R>(
        &self,
        mut store: impl AsContextMut<Data = T>,
        start: u32,
        len: usize,
        read: impl FnOnce(StorageType, &[u8], &mut T) -> R,
    ) -> Result<R> {
        let (data, opaque) = store.as_context_mut().0.data_and_opaque_mut();
        let store = AutoAssertNoGc::new(opaque);
        let (array, offset, size, ty) =
            self.checked_numeric_range(&store, start, len, false, None)?;
        let bytes = store
            .require_gc_store()?
            .gc_object_data(array.as_gc_ref())?
            .slice(offset, size)?;
        Ok(read(ty, bytes, data))
    }

    fn numeric_range(
        &self,
        store: &AutoAssertNoGc<'_>,
        start: u32,
        count: usize,
        write: bool,
        expected: StorageType,
    ) -> Result<(VMArrayRef, u32, u32)> {
        let (array, offset, size, _) =
            self.checked_numeric_range(store, start, count, write, Some(expected))?;
        Ok((array, offset, size))
    }

    // None selects either packed integer type for a read-only borrow.
    #[inline]
    fn checked_numeric_range(
        &self,
        store: &AutoAssertNoGc<'_>,
        start: u32,
        count: usize,
        write: bool,
        expected: Option<StorageType>,
    ) -> Result<(VMArrayRef, u32, u32, StorageType)> {
        assert!(
            self.comes_from_same_store(store),
            "attempted to use an array with the wrong store",
        );
        let Some((field, base)) = store.engine().signatures()
            .array_field_and_base(self.type_index(store)?)
        else {
            bail_bug!("invalid array type or layout");
        };
        let expected = match expected {
            Some(ty) => {
                ensure!(
                    field.element_type == ty.to_wasm_storage_type(),
                    "array elements must be {ty}"
                );
                ty
            }
            None => {
                ensure!(!write, "packed array borrow must be read-only");
                match field.element_type {
                    wasmtime_environ::WasmStorageType::I8 => StorageType::I8,
                    wasmtime_environ::WasmStorageType::I16 => StorageType::I16,
                    _ => crate::bail!("expected a packed i8 or i16 array for reading"),
                }
            }
        };
        let width = match expected {
            StorageType::I8 => 1,
            StorageType::I16 => 2,
            StorageType::ValType(ValType::I32 | ValType::F32) => 4,
            StorageType::ValType(ValType::I64 | ValType::F64) => 8,
            _ => crate::bail!("unsupported numeric storage type"),
        };
        ensure!(
            !write || field.mutable,
            "array elements are not mutable",
        );
        let array = self.arrayref(store)?.unchecked_copy();
        let len = array.len(store)?;
        let count = u32::try_from(count)?;
        ensure!(
            start <= len && count <= len - start,
            "array range starting at {start} with length {count} exceeds {len}",
        );
        let offset = base
            .checked_add(
                start
                    .checked_mul(width)
                    .context("array byte index overflows")?,
            )
            .context("array byte range offset overflows")?;
        let size = count
            .checked_mul(width)
            .context("array byte length overflows")?;
        Ok((array, offset, size, expected))
    }

    #[inline]
    pub(crate) fn comes_from_same_store(&self, store: &StoreOpaque) -> bool {
        self.inner.comes_from_same_store(store)
    }

    /// Get this `arrayref`'s type.
    ///
    /// # Errors
    ///
    /// Return an error if this reference has been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if this reference is associated with a different store.
    pub fn ty(&self, store: impl AsContext) -> Result<ArrayType> {
        self._ty(store.as_context().0)
    }

    pub(crate) fn _ty(&self, store: &StoreOpaque) -> Result<ArrayType> {
        assert!(self.comes_from_same_store(store));
        let index = self.type_index(store)?;
        match ArrayType::from_shared_type_index(store.engine(), index) {
            Some(ty) => Ok(ty),
            None => bail_bug!("invalid array type index"),
        }
    }

    /// Does this `arrayref` match the given type?
    ///
    /// That is, is this array's type a subtype of the given type?
    ///
    /// # Errors
    ///
    /// Return an error if this reference has been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if this reference is associated with a different store or if the
    /// type is not associated with the store's engine.
    pub fn matches_ty(&self, store: impl AsContext, ty: &ArrayType) -> Result<bool> {
        self._matches_ty(store.as_context().0, ty)
    }

    pub(crate) fn _matches_ty(&self, store: &StoreOpaque, ty: &ArrayType) -> Result<bool> {
        assert!(self.comes_from_same_store(store));
        Ok(self._ty(store)?.matches(ty))
    }

    pub(crate) fn ensure_matches_ty(&self, store: &StoreOpaque, ty: &ArrayType) -> Result<()> {
        if !self.comes_from_same_store(store) {
            bail!("function used with wrong store");
        }
        if self._matches_ty(store, ty)? {
            Ok(())
        } else {
            let actual_ty = self._ty(store)?;
            bail!("type mismatch: expected `(ref {ty})`, found `(ref {actual_ty})`")
        }
    }

    /// Get the length of this array.
    ///
    /// # Errors
    ///
    /// Return an error if this reference has been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if this reference is associated with a different store.
    pub fn len(&self, store: impl AsContext) -> Result<u32> {
        self._len(store.as_context().0)
    }

    pub(crate) fn _len(&self, store: &StoreOpaque) -> Result<u32> {
        assert!(self.comes_from_same_store(store));
        let gc_ref = self.inner.try_gc_ref(store)?;
        debug_assert!({
            let header = store.require_gc_store()?.header(gc_ref)?;
            header.matches_kind(VMGcKind::ArrayRef)
        });
        let arrayref = gc_ref.as_arrayref_unchecked();
        arrayref.len(store)
    }

    /// Get the values of this array's elements.
    ///
    /// Note that `i8` and `i16` element values are zero-extended into
    /// `Val::I32(_)`s.
    ///
    /// GC references are returned as unrooted references
    /// ([`MaybeRooted::Unrooted`](crate::MaybeRooted::Unrooted)), valid until
    /// the store's GC heap next changes; root them with
    /// [`Val::ensure_rooted`] or [`Val::ensure_all_rooted`] to keep them for
    /// longer.
    ///
    /// # Errors
    ///
    /// Return an error if this reference has been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if this reference is associated with a different store.
    pub fn elems<'a, T: 'static>(
        &'a self,
        store: impl Into<StoreContext<'a, T>>,
    ) -> Result<impl ExactSizeIterator<Item = Val> + 'a> {
        self._elems(store.into().0)
    }

    pub(crate) fn _elems<'a>(
        &'a self,
        store: &'a StoreOpaque,
    ) -> Result<impl ExactSizeIterator<Item = Val> + 'a> {
        assert!(self.comes_from_same_store(store));

        let gc_ref = self.inner.try_gc_ref(store)?;
        let header = store.require_gc_store()?.header(gc_ref)?;
        debug_assert!(header.matches_kind(VMGcKind::ArrayRef));

        let len = self._len(store)?;

        return Ok(Elems {
            arrayref: self,
            store,
            index: 0,
            len,
        });

        struct Elems<'a> {
            arrayref: &'a ArrayRef,
            store: &'a StoreOpaque,
            index: u32,
            len: u32,
        }

        impl Iterator for Elems<'_> {
            type Item = Val;

            #[inline]
            fn next(&mut self) -> Option<Self::Item> {
                let i = self.index;
                debug_assert!(i <= self.len);
                if i >= self.len {
                    return None;
                }
                self.index += 1;
                self.arrayref._get(self.store, i).ok()
            }

            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let len = self.len - self.index;
                let len = usize::try_from(len).unwrap();
                (len, Some(len))
            }
        }

        impl ExactSizeIterator for Elems<'_> {
            #[inline]
            fn len(&self) -> usize {
                let len = self.len - self.index;
                usize::try_from(len).unwrap()
            }
        }
    }

    fn header<'a>(&self, store: &'a StoreOpaque) -> Result<&'a VMGcHeader> {
        assert!(self.comes_from_same_store(&store));
        let gc_ref = self.inner.try_gc_ref(store)?;
        Ok(store.require_gc_store()?.header(gc_ref)?)
    }

    fn arrayref<'a>(&self, store: &'a StoreOpaque) -> Result<&'a VMArrayRef> {
        assert!(self.comes_from_same_store(&store));
        let gc_ref = self.inner.try_gc_ref(store)?;
        debug_assert!(self.header(store)?.matches_kind(VMGcKind::ArrayRef));
        Ok(gc_ref.as_arrayref_unchecked())
    }

    pub(crate) fn layout(&self, store: &StoreOpaque) -> Result<GcArrayLayout> {
        assert!(self.comes_from_same_store(&store));
        let type_index = self.type_index(store)?;
        super::gc_array_layout(store.engine(), type_index)
    }

    fn field_ty(&self, store: &StoreOpaque) -> Result<FieldType> {
        let ty = self._ty(store)?;
        Ok(ty.field_type())
    }

    /// Get this array's `index`th element.
    ///
    /// Note that `i8` and `i16` field values are zero-extended into
    /// `Val::I32(_)`s.
    ///
    /// GC references are returned as unrooted references
    /// ([`MaybeRooted::Unrooted`](crate::MaybeRooted::Unrooted)), valid until
    /// the store's GC heap next changes; root them with
    /// [`Val::ensure_rooted`] or [`Val::ensure_all_rooted`] to keep them for
    /// longer.
    ///
    /// # Errors
    ///
    /// Returns an `Err(_)` if the index is out of bounds or this reference has
    /// been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if this reference is associated with a different store.
    pub fn get(&self, store: impl AsContext, index: u32) -> Result<Val> {
        self._get(store.as_context().0, index)
    }

    pub(crate) fn _get(&self, store: &StoreOpaque, index: u32) -> Result<Val> {
        assert!(
            self.comes_from_same_store(store),
            "attempted to use an array with the wrong store",
        );
        let arrayref = self.arrayref(store)?;
        let field_ty = self.field_ty(store)?;
        let layout = self.layout(store)?;
        let len = arrayref.len(store)?;
        ensure!(
            index < len,
            "index out of bounds: the length is {len} but the index is {index}"
        );
        arrayref.read_elem(store, &layout, field_ty.element_type(), index)
    }

    /// Set this array's `index`th element.
    ///
    /// # Errors
    ///
    /// Returns an error in the following scenarios:
    ///
    /// * When given a value of the wrong type, such as trying to write an `f32`
    ///   value into an array of `i64` elements.
    ///
    /// * When the array elements are not mutable.
    ///
    /// * When `index` is not within the range `0..self.len(ctx)`.
    ///
    /// * When `value` is a GC reference that has since been unrooted.
    ///
    /// # Panics
    ///
    /// Panics if either this reference or the given `value` is associated with
    /// a different store.
    pub fn set(&self, mut store: impl AsContextMut, index: u32, value: Val) -> Result<()> {
        self._set(store.as_context_mut().0, index, value)
    }

    pub(crate) fn _set(&self, store: &mut StoreOpaque, index: u32, value: Val) -> Result<()> {
        assert!(
            self.comes_from_same_store(store),
            "attempted to use an array with the wrong store",
        );
        assert!(
            value.comes_from_same_store(store),
            "attempted to use a value with the wrong store",
        );
        value
            .validate_rooted()
            .with_context(|| format!("cannot set element {index}: unrooted value"))?;

        let mut store = AutoAssertNoGc::new(store);

        let field_ty = self.field_ty(&store)?;
        ensure!(
            field_ty.mutability().is_var(),
            "cannot set element {index}: array elements are not mutable"
        );

        value
            .ensure_matches_ty(&store, &field_ty.element_type().unpack())
            .with_context(|| format!("cannot set element {index}: type mismatch"))?;

        let layout = self.layout(&store)?;
        let arrayref = self.arrayref(&store)?.unchecked_copy();

        let len = arrayref.len(&store)?;
        ensure!(
            index < len,
            "index out of bounds: the length is {len} but the index is {index}"
        );

        arrayref.write_elem(&mut store, &layout, field_ty.element_type(), index, value)
    }

    pub(crate) fn type_index(&self, store: &StoreOpaque) -> Result<VMSharedTypeIndex> {
        let gc_ref = self.inner.try_gc_ref(store)?;
        let header = store.require_gc_store()?.header(gc_ref)?;
        debug_assert!(header.matches_kind(VMGcKind::ArrayRef));
        match header.ty() {
            Some(ty) => Ok(ty),
            None => bail_bug!("arrayrefs should have concrete types"),
        }
    }

    /// Create a new `Rooted<ArrayRef>` from the given GC reference.
    ///
    /// `gc_ref` should point to a valid `arrayref` and should belong to the
    /// store's GC heap. Failure to uphold these invariants is memory safe but
    /// will lead to general incorrectness such as panics or wrong results.
    pub(crate) fn from_cloned_gc_ref(
        store: &mut AutoAssertNoGc<'_>,
        gc_ref: VMGcRef,
    ) -> Rooted<Self> {
        debug_assert!(gc_ref.is_arrayref(&**store.unwrap_gc_store().gc_heap.get()));
        Rooted::new(store, gc_ref)
    }
}

unsafe impl WasmTy for Rooted<ArrayRef> {
    #[inline]
    fn valtype() -> ValType {
        ValType::Ref(RefType::new(false, HeapType::Array))
    }

    #[inline]
    fn compatible_with_store(&self, store: &StoreOpaque) -> bool {
        self.comes_from_same_store(store)
    }

    #[inline]
    fn dynamic_concrete_type_check(
        &self,
        store: &StoreOpaque,
        _nullable: bool,
        ty: &HeapType,
    ) -> Result<()> {
        match ty {
            HeapType::Any | HeapType::Eq | HeapType::Array => Ok(()),
            HeapType::ConcreteArray(ty) => self.ensure_matches_ty(store, ty),

            HeapType::Extern
            | HeapType::NoExtern
            | HeapType::Func
            | HeapType::ConcreteFunc(_)
            | HeapType::NoFunc
            | HeapType::I31
            | HeapType::Struct
            | HeapType::ConcreteStruct(_)
            | HeapType::Cont
            | HeapType::NoCont
            | HeapType::ConcreteCont(_)
            | HeapType::Exn
            | HeapType::NoExn
            | HeapType::None => bail!(
                "type mismatch: expected `(ref {ty})`, got `(ref {})`",
                self._ty(store)?,
            ),
        }
    }

    fn store(self, store: &mut AutoAssertNoGc<'_>, ptr: &mut MaybeUninit<ValRaw>) -> Result<()> {
        self.wasm_ty_store(store, ptr, ValRaw::anyref)
    }

    unsafe fn load(store: &mut AutoAssertNoGc<'_>, ptr: &ValRaw) -> Result<Self> {
        Self::wasm_ty_load(store, ptr.get_anyref(), ArrayRef::from_cloned_gc_ref)
    }
}

unsafe impl WasmTy for Option<Rooted<ArrayRef>> {
    #[inline]
    fn valtype() -> ValType {
        ValType::ARRAYREF
    }

    #[inline]
    fn compatible_with_store(&self, store: &StoreOpaque) -> bool {
        self.map_or(true, |x| x.comes_from_same_store(store))
    }

    #[inline]
    fn dynamic_concrete_type_check(
        &self,
        store: &StoreOpaque,
        nullable: bool,
        ty: &HeapType,
    ) -> Result<()> {
        match self {
            Some(s) => Rooted::<ArrayRef>::dynamic_concrete_type_check(s, store, nullable, ty),
            None => {
                ensure!(
                    nullable,
                    "expected a non-null reference, but found a null reference"
                );
                Ok(())
            }
        }
    }

    #[inline]
    fn is_vmgcref_and_points_to_object(&self) -> bool {
        self.is_some()
    }

    fn store(self, store: &mut AutoAssertNoGc<'_>, ptr: &mut MaybeUninit<ValRaw>) -> Result<()> {
        <Rooted<ArrayRef>>::wasm_ty_option_store(self, store, ptr, ValRaw::anyref)
    }

    unsafe fn load(store: &mut AutoAssertNoGc<'_>, ptr: &ValRaw) -> Result<Self> {
        <Rooted<ArrayRef>>::wasm_ty_option_load(
            store,
            ptr.get_anyref(),
            ArrayRef::from_cloned_gc_ref,
        )
    }
}

unsafe impl WasmTy for OwnedRooted<ArrayRef> {
    #[inline]
    fn valtype() -> ValType {
        ValType::Ref(RefType::new(false, HeapType::Array))
    }

    #[inline]
    fn compatible_with_store(&self, store: &StoreOpaque) -> bool {
        self.comes_from_same_store(store)
    }

    #[inline]
    fn dynamic_concrete_type_check(
        &self,
        store: &StoreOpaque,
        _: bool,
        ty: &HeapType,
    ) -> Result<()> {
        match ty {
            HeapType::Any | HeapType::Eq | HeapType::Array => Ok(()),
            HeapType::ConcreteArray(ty) => self.ensure_matches_ty(store, ty),

            HeapType::Extern
            | HeapType::NoExtern
            | HeapType::Func
            | HeapType::ConcreteFunc(_)
            | HeapType::NoFunc
            | HeapType::I31
            | HeapType::Struct
            | HeapType::ConcreteStruct(_)
            | HeapType::Cont
            | HeapType::NoCont
            | HeapType::ConcreteCont(_)
            | HeapType::Exn
            | HeapType::NoExn
            | HeapType::None => bail!(
                "type mismatch: expected `(ref {ty})`, got `(ref {})`",
                self._ty(store)?,
            ),
        }
    }

    fn store(self, store: &mut AutoAssertNoGc<'_>, ptr: &mut MaybeUninit<ValRaw>) -> Result<()> {
        self.wasm_ty_store(store, ptr, ValRaw::anyref)
    }

    unsafe fn load(store: &mut AutoAssertNoGc<'_>, ptr: &ValRaw) -> Result<Self> {
        Self::wasm_ty_load(store, ptr.get_anyref(), ArrayRef::from_cloned_gc_ref)
    }
}

unsafe impl WasmTy for Option<OwnedRooted<ArrayRef>> {
    #[inline]
    fn valtype() -> ValType {
        ValType::ARRAYREF
    }

    #[inline]
    fn compatible_with_store(&self, store: &StoreOpaque) -> bool {
        self.as_ref()
            .map_or(true, |x| x.comes_from_same_store(store))
    }

    #[inline]
    fn dynamic_concrete_type_check(
        &self,
        store: &StoreOpaque,
        nullable: bool,
        ty: &HeapType,
    ) -> Result<()> {
        match self {
            Some(s) => OwnedRooted::<ArrayRef>::dynamic_concrete_type_check(s, store, nullable, ty),
            None => {
                ensure!(
                    nullable,
                    "expected a non-null reference, but found a null reference"
                );
                Ok(())
            }
        }
    }

    #[inline]
    fn is_vmgcref_and_points_to_object(&self) -> bool {
        self.is_some()
    }

    fn store(self, store: &mut AutoAssertNoGc<'_>, ptr: &mut MaybeUninit<ValRaw>) -> Result<()> {
        <OwnedRooted<ArrayRef>>::wasm_ty_option_store(self, store, ptr, ValRaw::anyref)
    }

    unsafe fn load(store: &mut AutoAssertNoGc<'_>, ptr: &ValRaw) -> Result<Self> {
        <OwnedRooted<ArrayRef>>::wasm_ty_option_load(
            store,
            ptr.get_anyref(),
            ArrayRef::from_cloned_gc_ref,
        )
    }
}
