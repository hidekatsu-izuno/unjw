//! Temporary arrays used by the Nimbus effect implementation.
use super::*;
pub const CACHE: &str = "javax/swing/plaf/nimbus/Effect$ArrayCache";
pub const SOFT: &str = "Ljava/lang/ref/SoftReference;";
pub const BUFFERS: [(&str, &str, &str); 4] = [
    ("tmpIntArray", "getTmpIntArray", "(I)[I"),
    ("tmpByteArray1", "getTmpByteArray1", "(I)[B"),
    ("tmpByteArray2", "getTmpByteArray2", "(I)[B"),
    ("tmpByteArray3", "getTmpByteArray3", "(I)[B"),
];
pub(super) fn declare(f: &mut Definition) {
    f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
    for (field, name, descriptor) in BUFFERS {
        f.declare_field(PRIVATE, field, SOFT);
        f.declare_method(PROTECTED | NATIVE, name, descriptor);
    }
}
