//! Scalar JNI frames. Local references are opaque identities valid only
//! during the call. Never hand a GC reference or a Wasm address to C.
mod locals;
use jni_sys::*;
use libloading::Library;
pub(super) use locals::CallFrame;
use std::{cell::Cell, ffi::c_void, fmt::Write, ptr};

fn escape(value: &str) -> Option<String> {
    let mut result = String::new();
    for unit in value.encode_utf16() {
        match unit {
            47 => result.push('_'),
            95 => result.push_str("_1"),
            59 => result.push_str("_2"),
            91 => result.push_str("_3"),
            48..=51 if result.is_empty() || result.ends_with('_') => return None,
            48..=57 | 65..=90 | 97..=122 => result.push(char::from(unit as u8)),
            _ => write!(result, "_0{unit:04x}").ok()?,
        }
    }
    Some(result)
}

/// Short and long JNI names in the order used for native method resolution.
pub fn names(class: &str, method: &str, descriptor: &str) -> Option<[String; 2]> {
    let short = format!("Java_{}_{}", escape(class)?, escape(method)?);
    let (params, _) = descriptor.strip_prefix('(')?.split_once(')')?;
    let long = format!("{short}__{}", escape(params)?);
    Some([short, long])
}

// jni-sys 0.3 ends at GetModule. Keep its nullable function pointer
// representation and append the two slots introduced by JNI 21 and 24.
// Do not zero-initialize jni-sys 0.4's non-null function pointers.
#[repr(C)]
struct NativeTable {
    base: JNINativeInterface_,
    is_virtual_thread: Option<extern "system" fn(*mut JNIEnv, jobject) -> jboolean>,
    get_string_utf_length_as_long: Option<extern "system" fn(*mut JNIEnv, jstring) -> jlong>,
}

const _: () = {
    let slot = std::mem::size_of::<JNIEnv>();
    assert!(std::mem::offset_of!(NativeTable, is_virtual_thread) == 234 * slot);
    assert!(std::mem::offset_of!(NativeTable, get_string_utf_length_as_long) == 235 * slot);
    assert!(std::mem::size_of::<NativeTable>() == 236 * slot);
    assert!(std::mem::size_of::<JNIInvokeInterface_>() == 8 * slot);
};

thread_local! {
    static VERSION: Cell<jint> = const { Cell::new(JNI_VERSION_1_8) };
    static TABLE: NativeTable = {
        // SAFETY: jni-sys 0.3 uses only nullable pointers and Option<extern fn>
        // in this table. Unimplemented JNI slots remain null.
        let mut t: JNINativeInterface_ = unsafe { std::mem::zeroed() };
        t.GetVersion = Some(version);
        t.GetJavaVM = Some(get_vm);
        t.EnsureLocalCapacity = Some(locals::ensure);
        t.PushLocalFrame = Some(locals::push);
        t.PopLocalFrame = Some(locals::pop);
        t.NewLocalRef = Some(locals::local);
        t.DeleteLocalRef = Some(locals::delete);
        t.GetObjectRefType = Some(locals::ref_type);
        t.IsSameObject = Some(locals::same);
        t.GetObjectClass = Some(locals::object_class);
        t.IsInstanceOf = Some(locals::instance);
        t.ExceptionCheck = Some(check);
        t.ExceptionOccurred = Some(occurred);
        t.ExceptionClear = Some(clear);
        t.ExceptionDescribe = Some(clear);
        NativeTable {
            base: t,
            is_virtual_thread: None,
            get_string_utf_length_as_long: None,
        }
    };
    // Derive the pointer from the entire table, including both tail slots.
    static ENV: Cell<JNIEnv> = Cell::new(TABLE.with(|table| ptr::from_ref(table).cast()));
}

// The JNI invocation table and its address are immutable for the life of the process.
struct Vm(JavaVM);
// SAFETY: The pointer references a static, immutable function table only.
unsafe impl Sync for Vm {}
struct Invocation(JNIInvokeInterface_);
// SAFETY: The table contains null reserved fields and a stateless callback.
unsafe impl Sync for Invocation {}
static INVOCATION: Invocation = Invocation(JNIInvokeInterface_ {
    reserved0: ptr::null_mut(),
    reserved1: ptr::null_mut(),
    reserved2: ptr::null_mut(),
    DestroyJavaVM: None,
    AttachCurrentThread: None,
    DetachCurrentThread: None,
    GetEnv: Some(get_env),
    AttachCurrentThreadAsDaemon: None,
});
static VM: Vm = Vm(&INVOCATION.0);
fn set_version(release: i32) {
    VERSION.set(match release {
        ..=8 => JNI_VERSION_1_8,
        9 => JNI_VERSION_9,
        10..=18 => JNI_VERSION_10,
        19 => JNI_VERSION_19,
        20 => JNI_VERSION_20,
        21..=23 => JNI_VERSION_21,
        _ => JNI_VERSION_24,
    });
}

fn supported(v: jint) -> bool {
    v <= VERSION.get()
        && matches!(
            v,
            JNI_VERSION_1_1
                | JNI_VERSION_1_2
                | JNI_VERSION_1_4
                | JNI_VERSION_1_6
                | JNI_VERSION_1_8
                | JNI_VERSION_9
                | JNI_VERSION_10
                | JNI_VERSION_19
                | JNI_VERSION_20
                | JNI_VERSION_21
                | JNI_VERSION_24
        )
}

extern "system" fn version(_: *mut JNIEnv) -> jint {
    VERSION.get()
}
extern "system" fn get_env(_: *mut JavaVM, out: *mut *mut c_void, v: jint) -> jint {
    if out.is_null() {
        return JNI_ERR;
    }
    let status = if !locals::attached() {
        JNI_EDETACHED
    } else if !supported(v) {
        JNI_EVERSION
    } else {
        JNI_OK
    };
    // SAFETY: JNI GetEnv requires a writable pointer-sized out parameter.
    unsafe {
        out.write(if status == JNI_OK {
            ENV.with(Cell::as_ptr).cast()
        } else {
            ptr::null_mut()
        })
    };
    status
}
extern "system" fn get_vm(_: *mut JNIEnv, out: *mut *mut JavaVM) -> jint {
    if out.is_null() {
        return JNI_ERR;
    }
    // SAFETY: JNI GetJavaVM requires a writable JavaVM* out parameter.
    unsafe { out.write(ptr::from_ref(&VM.0).cast_mut()) };
    JNI_OK
}
extern "system" fn check(_: *mut JNIEnv) -> jboolean {
    JNI_FALSE
}
extern "system" fn occurred(_: *mut JNIEnv) -> jthrowable {
    ptr::null_mut()
}
extern "system" fn clear(_: *mut JNIEnv) {}

/// Initialize JNI bindings when a library is first loaded by Java.
///
/// # Safety
/// The caller trusts the library to obey the JNI ABI and to call only
/// supported VM functions.
pub(super) unsafe fn on_load(lib: &Library, release: i32) -> Result<(), String> {
    type Hook = unsafe extern "system" fn(*mut JavaVM, *mut c_void) -> jint;
    // SAFETY: JNI_OnLoad has this fixed signature in conforming libraries.
    if let Ok(hook) = unsafe { lib.get::<Hook>(b"JNI_OnLoad") } {
        let _frame = CallFrame::enter(release, true).ok_or("cannot allocate JNI local frame")?;
        // SAFETY: VM and the invocation interface have static lifetimes.
        let v = unsafe { hook(ptr::from_ref(&VM.0).cast_mut(), ptr::null_mut()) };
        if !supported(v) {
            return Err(format!("unsupported JNI version 0x{v:08X}"));
        }
    }
    Ok(())
}

/// Notify a successfully registered JNI library before releasing its handle.
///
/// # Safety
/// The library must provide the JNI ABI for its optional unload hook and
/// use only supported JNI operations. Its handle must outlive this call.
pub(super) unsafe fn on_unload(lib: &Library, release: i32) {
    type Hook = unsafe extern "system" fn(*mut JavaVM, *mut c_void);
    // SAFETY: The caller guarantees the exported hook has this JNI signature.
    let Ok(hook) = (unsafe { lib.get::<Hook>(b"JNI_OnUnload") }) else {
        return;
    };
    let Some(_frame) = CallFrame::enter(release, true) else {
        return;
    };
    // SAFETY: VM has static lifetime and a local frame covers the callback.
    unsafe { hook(ptr::from_ref(&VM.0).cast_mut(), ptr::null_mut()) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn environment_is_thread_local() {
        use super::*;
        fn query(version: jint, expected: jint) {
            let mut out = ptr::dangling_mut::<u8>().cast();
            assert_eq!(
                get_env(ptr::from_ref(&VM.0).cast_mut(), &mut out, version),
                expected
            );
            assert_eq!(out.is_null(), expected != JNI_OK);
        }
        let frame = CallFrame::enter(25, true).unwrap();
        query(JNI_VERSION_24, JNI_OK);
        query(-1, JNI_EVERSION);
        std::thread::spawn(|| query(JNI_VERSION_1_8, JNI_EDETACHED))
            .join()
            .unwrap();
        query(JNI_VERSION_24, JNI_OK);
        drop(frame);
        query(JNI_VERSION_1_8, JNI_EDETACHED);
    }

    #[test]
    fn native_names() {
        assert_eq!(
            super::names("p/Outer$C", "a_b", "(IJ)Z").unwrap(),
            ["Java_p_Outer_00024C_a_1b", "Java_p_Outer_00024C_a_1b__IJ"]
        );
        assert!(super::names("p/1", "f", "()I").is_none());
    }
}
