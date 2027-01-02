//! Logical Java fields of WasmGC objects crossing the archive runtime ABI.

use wasmtime::{
    AnyRef, ArrayRef, AsContext, AsContextMut, EqRef, FieldType, HeapType, MaybeRooted, Result,
    Rooted, StorageType, StructRef, StructRefPre, StructType, Unrooted, Val, ValType,
};

// WasmGC roots are reusable only by modules with matching concrete types.
#[derive(Hash)]
pub struct StructKey(pub StructType);

impl PartialEq for StructKey {
    fn eq(&self, other: &Self) -> bool {
        StructType::eq(&self.0, &other.0)
    }
}

impl Eq for StructKey {}

fn header(ty: &StructType) -> usize {
    // Archive modules linked with identity hashes prepend a nullable i31 hash.
    // Modules without identity hashing have payload only.
    usize::from(ty.field(0).is_some_and(|field| {
        matches!(field.element_type(), StorageType::ValType(ValType::Ref(reference))
            if matches!(reference.heap_type(), HeapType::I31))
    }))
}

pub trait PayloadType {
    fn payload_field(&self, index: usize) -> Option<FieldType>;
    fn payload_fields(&self) -> impl ExactSizeIterator<Item = FieldType> + '_;
}

impl PayloadType for StructType {
    fn payload_field(&self, index: usize) -> Option<FieldType> {
        self.field(index + header(self))
    }

    fn payload_fields(&self) -> impl ExactSizeIterator<Item = FieldType> + '_ {
        self.fields().skip(header(self))
    }
}

pub trait Payload {
    fn payload_field(&self, store: impl AsContextMut, index: usize) -> Result<Val>;
    fn set_payload_field(&self, store: impl AsContextMut, index: usize, value: Val) -> Result<()>;
}

impl Payload for StructRef {
    fn payload_field(&self, mut store: impl AsContextMut, index: usize) -> Result<Val> {
        let offset = header(&self.ty(store.as_context())?);
        let mut value = self.field(store.as_context(), index + offset)?;
        value.ensure_rooted(store.as_context_mut())?;
        Ok(value)
    }

    fn set_payload_field(
        &self,
        mut store: impl AsContextMut,
        index: usize,
        value: Val,
    ) -> Result<()> {
        let offset = header(&self.ty(store.as_context())?);
        self.set_field(store.as_context_mut(), index + offset, value)
    }
}

pub trait RootedGcExt {
    fn rooted_struct(&self, store: impl AsContextMut) -> Result<Option<Rooted<StructRef>>>;
    fn rooted_array(&self, store: impl AsContextMut) -> Result<Option<Rooted<ArrayRef>>>;
    fn rooted_eqref(&self, store: impl AsContextMut) -> Result<Option<Rooted<EqRef>>>;
    fn unwrap_rooted_struct(&self, store: impl AsContextMut) -> Result<Rooted<StructRef>>;
    fn unwrap_rooted_array(&self, store: impl AsContextMut) -> Result<Rooted<ArrayRef>>;
}

impl RootedGcExt for MaybeRooted<AnyRef> {
    fn rooted_struct(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<StructRef>>> {
        let unrooted = self.to_unrooted(store.as_context())?;
        unrooted
            .as_struct(store.as_context())?
            .map(|s| s.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_array(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<ArrayRef>>> {
        let unrooted = self.to_unrooted(store.as_context())?;
        unrooted
            .as_array(store.as_context())?
            .map(|a| a.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_eqref(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<EqRef>>> {
        let unrooted = self.to_unrooted(store.as_context())?;
        unrooted
            .as_eqref(store.as_context())?
            .map(|e| e.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn unwrap_rooted_struct(&self, mut store: impl AsContextMut) -> Result<Rooted<StructRef>> {
        let rooted = self.to_rooted(store.as_context_mut())?;
        rooted
            .unwrap_struct(store.as_context())?
            .to_rooted(store.as_context_mut())
    }

    fn unwrap_rooted_array(&self, mut store: impl AsContextMut) -> Result<Rooted<ArrayRef>> {
        let rooted = self.to_rooted(store.as_context_mut())?;
        rooted
            .unwrap_array(store.as_context())?
            .to_rooted(store.as_context_mut())
    }
}

impl RootedGcExt for Rooted<AnyRef> {
    fn rooted_struct(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<StructRef>>> {
        self.as_struct(store.as_context())?
            .map(|s| s.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_array(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<ArrayRef>>> {
        self.as_array(store.as_context())?
            .map(|a| a.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_eqref(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<EqRef>>> {
        self.as_eqref(store.as_context())?
            .map(|e| e.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn unwrap_rooted_struct(&self, mut store: impl AsContextMut) -> Result<Rooted<StructRef>> {
        self.unwrap_struct(store.as_context())?
            .to_rooted(store.as_context_mut())
    }

    fn unwrap_rooted_array(&self, mut store: impl AsContextMut) -> Result<Rooted<ArrayRef>> {
        self.unwrap_array(store.as_context())?
            .to_rooted(store.as_context_mut())
    }
}

impl RootedGcExt for Rooted<EqRef> {
    fn rooted_struct(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<StructRef>>> {
        self.as_struct(store.as_context())?
            .map(|s| s.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_array(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<ArrayRef>>> {
        self.as_array(store.as_context())?
            .map(|a| a.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_eqref(&self, _store: impl AsContextMut) -> Result<Option<Rooted<EqRef>>> {
        Ok(Some(*self))
    }

    fn unwrap_rooted_struct(&self, mut store: impl AsContextMut) -> Result<Rooted<StructRef>> {
        self.unwrap_struct(store.as_context())?
            .to_rooted(store.as_context_mut())
    }

    fn unwrap_rooted_array(&self, mut store: impl AsContextMut) -> Result<Rooted<ArrayRef>> {
        self.unwrap_array(store.as_context())?
            .to_rooted(store.as_context_mut())
    }
}

impl RootedGcExt for Unrooted<AnyRef> {
    fn rooted_struct(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<StructRef>>> {
        self.as_struct(store.as_context())?
            .map(|s| s.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_array(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<ArrayRef>>> {
        self.as_array(store.as_context())?
            .map(|a| a.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn rooted_eqref(&self, mut store: impl AsContextMut) -> Result<Option<Rooted<EqRef>>> {
        self.as_eqref(store.as_context())?
            .map(|e| e.to_rooted(store.as_context_mut()))
            .transpose()
    }

    fn unwrap_rooted_struct(&self, mut store: impl AsContextMut) -> Result<Rooted<StructRef>> {
        self.to_rooted(store.as_context_mut())?
            .unwrap_struct(store.as_context())?
            .to_rooted(store.as_context_mut())
    }

    fn unwrap_rooted_array(&self, mut store: impl AsContextMut) -> Result<Rooted<ArrayRef>> {
        self.to_rooted(store.as_context_mut())?
            .unwrap_array(store.as_context())?
            .to_rooted(store.as_context_mut())
    }
}

pub fn rooted_elems(array: &ArrayRef, mut store: impl AsContextMut) -> Result<Vec<Val>> {
    let mut vals: Vec<Val> = array.elems(store.as_context())?.collect();
    Val::ensure_all_rooted(store.as_context_mut(), &mut vals)?;
    Ok(vals)
}

pub fn ref_eq(
    store: impl AsContext,
    a: &MaybeRooted<AnyRef>,
    b: &MaybeRooted<AnyRef>,
) -> Result<bool> {
    let a = a.to_unrooted(store.as_context())?;
    let b = b.to_unrooted(store.as_context())?;
    Unrooted::ref_eq(store.as_context(), &a, &b)
}

pub struct PayloadAllocator {
    allocator: StructRefPre,
    header: bool,
}

impl PayloadAllocator {
    pub fn new(store: impl AsContextMut, ty: StructType) -> Self {
        let header = header(&ty) != 0;
        Self {
            allocator: StructRefPre::new(store, ty),
            header,
        }
    }

    pub fn allocate(
        store: impl AsContextMut,
        allocator: &Self,
        values: &[Val],
    ) -> Result<Rooted<StructRef>> {
        if allocator.header {
            let fields: Vec<_> = std::iter::once(Val::AnyRef(None))
                .chain(values.iter().cloned())
                .collect();
            StructRef::new(store, &allocator.allocator, &fields)
        } else {
            StructRef::new(store, &allocator.allocator, values)
        }
    }
}
