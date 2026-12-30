//! Scalar JNI frames. Local references are opaque identities valid only
//! during the call. Never hand a GC reference or a Wasm address to C.
use jni_sys::*;
use libloading::Library;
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

thread_local! {
    static VERSION: Cell<jint> = const { Cell::new(JNI_VERSION_1_8) };
    static TABLE: JNINativeInterface_ = {
        // SAFETY: jni-sys 0.3 uses only nullable pointers and Option<extern fn>
        // in this table. Unimplemented JNI slots remain null.
        let mut t: JNINativeInterface_ = unsafe { std::mem::zeroed() };
        t.GetVersion = Some(version);
        t.GetJavaVM = Some(get_vm);
        t.NewLocalRef = Some(local);
        t.DeleteLocalRef = Some(delete);
        t.GetObjectRefType = Some(ref_type);
        t.IsSameObject = Some(same);
        t.GetObjectClass = Some(object_class);
        t.IsInstanceOf = Some(instance);
        t.ExceptionCheck = Some(check);
        t.ExceptionOccurred = Some(occurred);
        t.ExceptionClear = Some(clear);
        t.ExceptionDescribe = Some(clear);
        t
    };
    static ENV: Cell<JNIEnv> = Cell::new(TABLE.with(ptr::from_ref));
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
static INSTANCE: u8 = 1;
static CLASS: u8 = 2;
static META: u8 = 3;
fn token(identity: &'static u8) -> jobject {
    ptr::from_ref(identity).cast_mut().cast()
}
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

pub(super) fn frame(release: i32, is_static: bool) -> [*mut c_void; 2] {
    set_version(release);
    let receiver = if is_static { &CLASS } else { &INSTANCE };
    [ENV.with(Cell::as_ptr).cast(), token(receiver).cast()]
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
    let valid = supported(v);
    // SAFETY: JNI GetEnv requires a writable pointer-sized out parameter.
    unsafe {
        out.write(if valid {
            ENV.with(Cell::as_ptr).cast()
        } else {
            ptr::null_mut()
        })
    };
    if valid { JNI_OK } else { JNI_EVERSION }
}
extern "system" fn get_vm(_: *mut JNIEnv, out: *mut *mut JavaVM) -> jint {
    if out.is_null() {
        return JNI_ERR;
    }
    // SAFETY: JNI GetJavaVM requires a writable JavaVM* out parameter.
    unsafe { out.write(ptr::from_ref(&VM.0).cast_mut()) };
    JNI_OK
}
extern "system" fn same(_: *mut JNIEnv, a: jobject, b: jobject) -> jboolean {
    (a == b).into()
}
extern "system" fn local(_: *mut JNIEnv, obj: jobject) -> jobject {
    obj
}
extern "system" fn delete(_: *mut JNIEnv, _: jobject) {}
extern "system" fn ref_type(_: *mut JNIEnv, obj: jobject) -> jobjectRefType {
    if obj.is_null() {
        jobjectRefType::JNIInvalidRefType
    } else {
        jobjectRefType::JNILocalRefType
    }
}
extern "system" fn object_class(_: *mut JNIEnv, obj: jobject) -> jclass {
    if obj == token(&INSTANCE) {
        token(&CLASS)
    } else {
        token(&META)
    }
}
extern "system" fn instance(env: *mut JNIEnv, obj: jobject, class: jclass) -> jboolean {
    (obj.is_null() || object_class(env, obj) == class).into()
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
        set_version(release);
        // SAFETY: VM and the invocation interface have static lifetimes.
        let v = unsafe { hook(ptr::from_ref(&VM.0).cast_mut(), ptr::null_mut()) };
        if !supported(v) {
            return Err(format!("unsupported JNI version 0x{v:08X}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_names() {
        assert_eq!(
            super::names("p/Outer$C", "a_b", "(IJ)Z").unwrap(),
            ["Java_p_Outer_00024C_a_1b", "Java_p_Outer_00024C_a_1b__IJ"]
        );
        assert!(super::names("p/1", "f", "()I").is_none());
    }
}
