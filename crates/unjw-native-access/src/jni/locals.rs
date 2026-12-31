//! Local references are indices, never host pointers. Slots belong to the
//! calling thread and are reclaimed together at a JNI frame boundary.
use super::{ENV, VERSION, set_version};
use jni_sys::*;
use std::{cell::RefCell, ffi::c_void, ptr};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Object {
    Instance,
    Class,
    Meta,
}

impl Object {
    fn class(self) -> Self {
        match self {
            Self::Instance => Self::Class,
            Self::Class | Self::Meta => Self::Meta,
        }
    }
}

enum Slot {
    Live(Object),
    Free(Option<usize>),
}

struct Frame {
    start: usize,
    free: Option<usize>,
    implicit: bool,
}

#[derive(Default)]
struct Locals {
    slots: Vec<Slot>,
    frames: Vec<Frame>,
}

thread_local! {
    static LOCALS: RefCell<Locals> = const { RefCell::new(Locals {
        slots: Vec::new(), frames: Vec::new(),
    }) };
}

// Until native threads can attach explicitly, only Java entry frames
// (including the two library hooks) have a current JNI environment.
pub(super) fn attached() -> bool {
    LOCALS.with_borrow(|refs| !refs.frames.is_empty())
}

impl Locals {
    fn ensure(&mut self, capacity: jint) -> jint {
        if !(0..=65536).contains(&capacity) {
            JNI_ERR
        } else if self.slots.try_reserve(capacity as usize).is_err() {
            JNI_ENOMEM
        } else {
            JNI_OK
        }
    }

    fn push(&mut self, capacity: jint, implicit: bool) -> jint {
        let status = self.ensure(capacity);
        if status != JNI_OK {
            return status;
        }
        if self.frames.try_reserve(1).is_err() {
            return JNI_ENOMEM;
        }
        self.frames.push(Frame {
            start: self.slots.len(),
            free: None,
            implicit,
        });
        JNI_OK
    }

    fn get(&self, reference: jobject) -> Option<Object> {
        match self.slots.get(reference.addr().checked_sub(1)?)? {
            Slot::Live(value) => Some(*value),
            Slot::Free(_) => None,
        }
    }

    fn insert(&mut self, value: Option<Object>) -> jobject {
        let (Some(value), Some(frame)) = (value, self.frames.last_mut()) else {
            return ptr::null_mut();
        };
        let index = if let Some(index) = frame.free {
            let Some(slot @ Slot::Free(_)) = self.slots.get_mut(index) else {
                return ptr::null_mut();
            };
            if let Slot::Free(next) = std::mem::replace(slot, Slot::Live(value)) {
                frame.free = next;
            }
            index
        } else {
            if self.slots.try_reserve(1).is_err() {
                return ptr::null_mut();
            }
            self.slots.push(Slot::Live(value));
            self.slots.len() - 1
        };
        ptr::without_provenance_mut(index + 1)
    }

    fn delete(&mut self, reference: jobject) {
        let Some(index) = reference.addr().checked_sub(1) else {
            return;
        };
        let Some(slot @ Slot::Live(_)) = self.slots.get_mut(index) else {
            return;
        };
        // Deleting an outer reference must not put its slot in the inner
        // frame's free list. A later pop would strand the replacement.
        if let Some(frame) = self.frames.iter_mut().rev().find(|f| f.start <= index) {
            *slot = Slot::Free(frame.free);
            frame.free = Some(index);
        }
    }
}

pub(crate) struct CallFrame {
    depth: usize,
    start: usize,
    version: jint,
    receiver: jobject,
}

impl CallFrame {
    pub(crate) fn enter(release: i32, is_static: bool) -> Option<Self> {
        LOCALS.with_borrow_mut(|refs| {
            let depth = refs.frames.len();
            let start = refs.slots.len();
            // One receiver plus the 16 references guaranteed on method entry.
            if refs.push(17, true) != JNI_OK {
                return None;
            }
            let version = VERSION.get();
            set_version(release);
            let receiver = refs.insert(Some(if is_static {
                Object::Class
            } else {
                Object::Instance
            }));
            Some(Self {
                depth,
                start,
                version,
                receiver,
            })
        })
    }

    pub(crate) fn args(&self) -> [*mut c_void; 2] {
        [
            ENV.with(std::cell::Cell::as_ptr).cast(),
            self.receiver.cast(),
        ]
    }
}

impl Drop for CallFrame {
    fn drop(&mut self) {
        LOCALS.with_borrow_mut(|refs| {
            refs.slots.truncate(self.start);
            refs.frames.truncate(self.depth);
        });
        VERSION.set(self.version);
    }
}

pub(super) extern "system" fn ensure(_: *mut JNIEnv, n: jint) -> jint {
    LOCALS.with_borrow_mut(|refs| refs.ensure(n))
}
pub(super) extern "system" fn push(_: *mut JNIEnv, n: jint) -> jint {
    LOCALS.with_borrow_mut(|refs| refs.push(n, false))
}
pub(super) extern "system" fn pop(_: *mut JNIEnv, result: jobject) -> jobject {
    LOCALS.with_borrow_mut(|refs| {
        let Some(frame) = refs.frames.last().filter(|f| !f.implicit) else {
            return ptr::null_mut();
        };
        let value = refs.get(result);
        refs.slots.truncate(frame.start);
        refs.frames.pop();
        refs.insert(value)
    })
}
pub(super) extern "system" fn same(_: *mut JNIEnv, a: jobject, b: jobject) -> jboolean {
    LOCALS
        .with_borrow(|refs| (a == b || refs.get(a).is_some_and(|x| Some(x) == refs.get(b))).into())
}
pub(super) extern "system" fn local(_: *mut JNIEnv, obj: jobject) -> jobject {
    LOCALS.with_borrow_mut(|refs| refs.insert(refs.get(obj)))
}
pub(super) extern "system" fn delete(_: *mut JNIEnv, obj: jobject) {
    LOCALS.with_borrow_mut(|refs| refs.delete(obj))
}
pub(super) extern "system" fn ref_type(_: *mut JNIEnv, obj: jobject) -> jobjectRefType {
    if LOCALS.with_borrow(|refs| refs.get(obj).is_some()) {
        jobjectRefType::JNILocalRefType
    } else {
        jobjectRefType::JNIInvalidRefType
    }
}
pub(super) extern "system" fn object_class(_: *mut JNIEnv, obj: jobject) -> jclass {
    LOCALS.with_borrow_mut(|refs| refs.insert(refs.get(obj).map(Object::class)))
}
pub(super) extern "system" fn instance(_: *mut JNIEnv, obj: jobject, class: jclass) -> jboolean {
    LOCALS.with_borrow(|refs| {
        (obj.is_null()
            || refs
                .get(obj)
                .is_some_and(|o| Some(o.class()) == refs.get(class)))
        .into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_reclaims_even_unpopped_frames() {
        let env = ptr::null_mut();
        let original = VERSION.get();
        {
            let call = CallFrame::enter(25, false).unwrap();
            let receiver = call.receiver;
            assert_eq!(push(env, 1), JNI_OK);
            let outer = local(env, receiver);
            assert_ne!(outer, receiver);
            assert_eq!(same(env, outer, receiver), JNI_TRUE);
            assert_eq!(push(env, 1), JNI_OK);
            let inner = local(env, outer);
            delete(env, outer);
            assert_eq!(same(env, inner, receiver), JNI_TRUE);
            let returned = pop(env, inner);
            assert_eq!(same(env, returned, receiver), JNI_TRUE);
            assert_eq!(LOCALS.with_borrow(|refs| refs.slots.len()), 2);
        }
        assert_eq!(VERSION.get(), original);
        LOCALS.with_borrow(|refs| {
            assert!(refs.frames.is_empty());
            assert!(refs.slots.is_empty());
        });
    }

    #[test]
    fn local_deletion_bounds_slot_usage() {
        let call = CallFrame::enter(21, true).unwrap();
        let env = ptr::null_mut();
        assert_eq!(push(env, 65537), JNI_ERR);
        assert_eq!(ensure(env, 0), JNI_OK);
        for _ in 0..10000 {
            let copy = local(env, call.receiver);
            assert!(!copy.is_null());
            delete(env, copy);
        }
        assert_eq!(LOCALS.with_borrow(|refs| refs.slots.len()), 2);
        assert!(pop(env, call.receiver).is_null());
        assert!(matches!(
            ref_type(env, call.receiver),
            jobjectRefType::JNILocalRefType
        ));
    }
}
