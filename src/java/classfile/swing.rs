//! Signatures for the Rust-backed Swing models. No bytecode or Java source
//! is needed for these declarations. An application library takes precedence.
use super::*;

const RANGE: &str = "javax/swing/DefaultBoundedRangeModel";
const MODEL: &str = "javax/swing/BoundedRangeModel";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const EVENT: &str = "javax/swing/event/ChangeEvent";
const NODE: &str = "javax/swing/UnjwListener";

pub(crate) fn declaration(name: &str) -> Option<ClassFile> {
    let mut f = ClassFile::native_declaration(name);
    match name {
        RANGE | MODEL => {
            let access = if name == MODEL {
                f.access |= INTERFACE | ABSTRACT;
                PUBLIC | ABSTRACT
            } else {
                f.interfaces
                    .extend([MODEL.into(), "java/io/Serializable".into()]);
                for key in ["value", "extent", "min", "max"] {
                    f.declare_field(PRIVATE, key, "I");
                }
                f.declare_field(PRIVATE, "isAdjusting", "Z");
                f.declare_field(PRIVATE, "listeners", "Ljava/lang/Object;");
                f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
                f.declare_method(PUBLIC | NATIVE, "<init>", "(IIII)V");
                f.declare_method(PROTECTED | NATIVE, "fireStateChanged", "()V");
                PUBLIC | NATIVE
            };
            for key in ["Value", "Extent", "Minimum", "Maximum"] {
                f.declare_method(access, &format!("set{key}"), "(I)V");
                f.declare_method(access, &format!("get{key}"), "()I");
            }
            f.declare_method(access, "setValueIsAdjusting", "(Z)V");
            f.declare_method(access, "getValueIsAdjusting", "()Z");
            f.declare_method(access, "setRangeProperties", "(IIIIZ)V");
            f.declare_method(
                access,
                "addChangeListener",
                "(Ljavax/swing/event/ChangeListener;)V",
            );
            f.declare_method(
                access,
                "removeChangeListener",
                "(Ljavax/swing/event/ChangeListener;)V",
            );
        }
        LISTENER => {
            f.access |= INTERFACE | ABSTRACT;
            f.interfaces.push("java/util/EventListener".into());
            f.declare_method(
                PUBLIC | ABSTRACT,
                "stateChanged",
                "(Ljavax/swing/event/ChangeEvent;)V",
            );
        }
        EVENT => {
            f.super_class = Some("java/util/EventObject".into());
            f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/lang/Object;)V");
        }
        NODE => {
            f.access = FINAL;
            f.declare_field(0, "listener", "Ljava/lang/Object;");
            f.declare_field(0, "next", "Ljava/lang/Object;");
        }
        _ => return None,
    }
    Some(f)
}

impl ClassFile {
    pub(crate) fn swing_binding(&self) -> bool {
        self.pool.entries.len() == 1 && matches!(self.name.as_str(), RANGE | EVENT)
    }
}
