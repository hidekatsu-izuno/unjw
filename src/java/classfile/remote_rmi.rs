//! Guest signatures for the optional JMX binding.
use super::*;
pub(crate) use unjw_remote_rmi::api::{SERVER, TLS_INIT};
pub(crate) const RECORD: &str = "unjw/management/RemoteJmxServer$Record";
pub(crate) const INPUT: &str = "unjw/management/RemoteJmxServer$Input";
pub(crate) const OUTPUT: &str = "unjw/management/RemoteJmxServer$Output";
pub(crate) fn declaration(name: &str) -> Option<ClassFile> {
    let mut f = ClassFile::native_declaration(name);
    f.access |= FINAL;
    match name {
        SERVER => {
            f.interfaces.push("java/lang/AutoCloseable".into());
            for key in [
                "listener",
                "authenticator",
                "beans",
                "peers",
                "reply",
                "empty",
            ] {
                f.declare_field(PRIVATE, key, "Ljava/lang/Object;");
            }
            f.declare_field(PRIVATE | VOLATILE, "closed", "Z");
            f.declare_field(PRIVATE, "handle", "J");
            for &(name, desc) in unjw_remote_rmi::api::METHODS {
                f.declare_method(PUBLIC | NATIVE, name, desc);
                if name != "getPort" {
                    f.methods
                        .last_mut()?
                        .exceptions
                        .push("java/io/IOException".into());
                }
            }
        }
        RECORD => {
            f.super_class = Some("java/io/DataOutputStream".into());
            f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/io/OutputStream;)V");
            f.interfaces.push("java/io/ObjectOutput".into());
            f.declare_method(PUBLIC | NATIVE, "writeObject", "(Ljava/lang/Object;)V");
        }
        INPUT => {
            f.super_class = Some("java/io/ObjectInputStream".into());
            f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/io/InputStream;)V");
            f.interfaces.push("java/io/ObjectInputFilter".into());
            f.declare_field(0, "handle", "J");
            f.declare_method(
                PUBLIC | NATIVE,
                "checkInput",
                "(Ljava/io/ObjectInputFilter$FilterInfo;)Ljava/io/ObjectInputFilter$Status;",
            );
            f.declare_method(
                PROTECTED | NATIVE,
                "resolveClass",
                "(Ljava/io/ObjectStreamClass;)Ljava/lang/Class;",
            );
            f.declare_method(
                PROTECTED | NATIVE,
                "resolveProxyClass",
                "([Ljava/lang/String;)Ljava/lang/Class;",
            );
        }
        OUTPUT => {
            f.super_class = Some("java/io/ObjectOutputStream".into());
            f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/io/OutputStream;)V");
            f.declare_method(PROTECTED | NATIVE, "annotateClass", "(Ljava/lang/Class;)V");
        }
        _ => return None,
    }
    Some(f)
}
impl ClassFile {
    pub(crate) fn rmi_binding(&self) -> bool {
        self.pool.entries.len() == 1
            && matches!(self.name.as_str(), SERVER | INPUT | OUTPUT | RECORD)
    }
}
