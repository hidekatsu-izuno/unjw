# Wasmtime dependency for unjw

This directory is based on the published `wasmtime` 52.0.1 crate. The upstream
revision is `f2806c6e85233af950703a0b7df4a804458563ed`. The published archive has
SHA-256 `296bb4d7374beecfc4894d5be5ff247ffe2f2c596eacff6c5845a69f10b3bd02`.
The upstream license is in [LICENSE](LICENSE).

The unjw changes expose `StoreContext::gc_heap_capacity()`,
`StoreContext::gc_heap_available_bytes()`, and
`StoreContext::gc_heap_maximum_bytes()` for the Java runtime. The copying
collector reports the distance from its allocation cursor to the end of the
active space. The other collectors report their free blocks or remaining
bump allocation space. The maximum comes from the GC backing memory type.
The host can read these values without allocating or requesting collection.
The copying collector also backs
`StoreContextMut::gc_register_finalizer` and
`StoreContextMut::gc_take_pending_finalizer`. It discovers registrations
after tracing ordinary roots and traces the newly pending objects before
reclaiming the old space. Pending objects remain roots across collections.
The store delivers each object with its registration token. A weak record
of delivery prevents registration again after resurrection.
Other collectors reject finalizer registration.

`WeakGcRef` is a store-bound weak handle. After tracing ordinary roots, the
copying collector updates weak handles to point to forwarded objects and
clears handles to unreachable objects. This precedes discovery of new
finalizable objects so that finalization cannot restore a cleared handle.
Upgrading a live handle makes an ordinary scope-bound root. Other collectors
reject weak handle registration.
The weak-collection generation exposed through `StoreContext` lets the
archive runtime skip re-scanning each reference queue until GC has processed
weak slots again.
When Wasmtime skips a collection because another thread has active Wasm
frames, the weak-reference generation, collection count and accumulated
collection time stay unchanged.

The `ArrayRef::copy_*_range_to_slice`, `copy_*_range_from_slice`,
`with_i8_range`, `with_i16_range`, `with_numeric_bytes`,
`with_two_numeric_ranges`, `copy_numeric_bytes_to_slice`, and
`copy_numeric_bytes_from_slice` methods transfer or borrow i8, i16, i32, i64,
f32 and f64 arrays by element index. They check the exact storage type, bounds
and write permission before accessing the range under a no-GC guard. Numeric
values use little-endian encoding, including the original NaN payloads. No
guest pointer leaves the callback or copy.

`ArrayRef::with_packed_bytes_and_data` accepts either i8 or i16, reports the
actual storage type and borrows little-endian bytes alongside disjoint host
state. The GC feature uses unjw's existing `bytemuck` dependency to check
alignment when borrowing i16 slices. Unaligned and big-endian reads retain
the element conversion path.

`ArrayRef::with_i8_range_mut` lends a checked mutable byte slice to a host
callback under the no-GC guard. `ArrayRefPre::matches_array` lets the host reuse
an allocator only for an identical runtime array type in the same store.

## Native build dependencies

unjw builds this crate and the sibling [fiber crate](../wasmtime-internal-fiber)
without a C compiler or external assembler. On ELF hosts, Rust's `global_asm!`
declares the same weak libunwind references as upstream's C helper. This keeps
static linking and the distinction between libgcc and libunwind intact. macOS
still resolves the optional section APIs from the image providing
`__register_frame`. Native unwind information remains enabled.

The optional `debug-builtins` entry points use versioned Rust exports.
unjw leaves this feature off. Windows executables enabling it separately
may need linker export directives for native debuggers.

The fiber crate comes from `wasmtime-internal-fiber` 52.0.1 at the same upstream
revision (crate SHA-256 `2eee0c732dda218cc37262219ae6fa0e0cf2e6dc5a0dfce70125b265e27a8d69`).
It retains upstream's stack switching. On Windows, inline Rust assembly reads
`NT_TIB.FiberData` using the SDK's architecture-specific thread pointer.
The build script still detects AddressSanitizer.
