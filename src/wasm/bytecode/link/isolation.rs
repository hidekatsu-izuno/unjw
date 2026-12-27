//! Check the closed set of classes before allowing private worker Stores.
//! Nothing observable may depend on the identity or lifetime of a replica.
use super::super::decode::{CallKind, Op};
use super::*;
use crate::java::classfile::ClassFile;

pub(super) fn stateless<R: Read + Seek>(classes: &Classes<R>, names: &[String]) -> bool {
    names.iter().all(|name| {
        let Some(file) = classes.loaded(name).and_then(|id| classes.file(id)) else { return false };
        file.super_class.as_deref() == Some("jakarta/servlet/http/HttpServlet")
            && file.fields.is_empty() && file.interfaces.is_empty()
            && file.methods.iter().all(|method| {
                if method.access & SYNCHRONIZED != 0 || method.name == "<clinit>" { return false; }
                let Some(code) = &method.code else { return false };
                let Ok(ops) = super::super::decode::instructions(&file,&code.bytes) else {return false};
                if method.name == "<init>" {
                    return matches!(&ops[..], [(_,Op::Load(_,0)),(_,Op::Call{method:m,..}),(_,Op::Return(None))]
                        if method.descriptor == "()V" && m.class == "jakarta/servlet/http/HttpServlet"
                            && m.name == "<init>" && m.descriptor=="()V");
                }
                if method.access & STATIC == 0 && method.name != "doGet" { return false; }
                ops.iter().all(|(_,op)| match op {
                    Op::Call {method:m,kind,..} if m.class == file.name => {
                        matches!(kind,CallKind::Static) && file.methods.iter().any(|decl|
                            decl.access & STATIC != 0 && decl.name==m.name && decl.descriptor==m.descriptor)
                    }
                    Op::Call {method:m,..} => compute::request_call(m) || library(m)
                        || (m.name=="<init>" && local_record(classes,&m.class)),
                    Op::New{name,..} => name=="java/lang/StringBuilder" || local_record(classes,name),
                    Op::NewReferenceArray{component,..} => component=="java/lang/String" || local_record(classes,component),
                    Op::Field{field,write:false,is_static:false,..} => local_record(classes,&field.class),
                    Op::InvokeDynamic(index) => file.dynamic_call(*index).is_ok_and(|site| {
                        concat::is_bootstrap(&site, classes.target_release())
                            && !site.descriptor.replace("Ljava/lang/String;", "").contains(['L','['])
                            && site.arguments.iter().all(|&i|matches!(file.literal(i),Ok(Literal::Number(_) | Literal::String(_))))
                    }),
                    _ => local(op)
                })
            })
    })
}

fn local(op: &Op) -> bool {
    use Op::*;
    matches!(
        op,
        Nop | Null
            | Constant(_)
            | String(_)
            | Load(..)
            | Store(..)
            | Increment(..)
            | Drop(_)
            | Duplicate { .. }
            | Swap
            | Numeric { .. }
            | Compare(..)
            | Divide { .. }
            | Jump(_)
            | Branch { .. }
            | Switch(_)
            | Return(_)
            | NewArray(_)
            | ArrayLength
            | ArrayAccess { .. }
    )
}

// Final request-local records may initialize their own scalar or String
// fields. No static state, subclass, arbitrary constructor or finalizer.
fn local_record<R: Read + Seek>(classes: &Classes<R>, name: &str) -> bool {
    let Some(file) = classes.loaded(name).and_then(|id| classes.file(id)) else {
        return false;
    };
    record(&file)
}

fn record(file: &ClassFile) -> bool {
    file.access & FINAL != 0
        && file.super_class.as_deref() == Some("java/lang/Object")
        && file.interfaces.is_empty()
        && file.fields.iter().all(|f| {
            f.access & STATIC == 0
                && matches!(
                    f.descriptor.as_str(),
                    "I" | "J" | "D" | "F" | "Z" | "C" | "B" | "S" | "Ljava/lang/String;"
                )
        })
        && file.methods.iter().all(|m| {
            m.name == "<init>"
                && m.code.as_ref().is_some_and(|code| {
                    super::super::decode::instructions(file, &code.bytes).is_ok_and(|ops| {
                        ops.iter().all(|(_, op)| match op {
                            Op::Call { method, .. } => {
                                method.class == "java/lang/Object"
                                    && method.name == "<init>"
                                    && method.descriptor == "()V"
                            }
                            Op::Field {
                                field,
                                is_static: false,
                                ..
                            } => field.class == file.name,
                            _ => local(op),
                        })
                    })
                })
        })
}

fn library(m: &MethodRef) -> bool {
    matches!(
        (m.class.as_str(), m.name.as_str(), m.descriptor.as_str()),
        ("java/lang/String", "length", "()I")
            | ("java/lang/String", "isEmpty", "()Z")
            | ("java/lang/String", "charAt", "(I)C")
            | (
                "java/lang/StringBuilder",
                "<init>",
                "()V" | "(I)V" | "(Ljava/lang/String;)V"
            )
            | (
                "java/lang/StringBuilder",
                "append",
                "(Ljava/lang/String;)Ljava/lang/StringBuilder;"
                    | "(I)Ljava/lang/StringBuilder;"
                    | "(J)Ljava/lang/StringBuilder;"
                    | "(F)Ljava/lang/StringBuilder;"
                    | "(D)Ljava/lang/StringBuilder;"
                    | "(Z)Ljava/lang/StringBuilder;"
                    | "(C)Ljava/lang/StringBuilder;"
            )
            | (
                "java/lang/StringBuilder",
                "toString",
                "()Ljava/lang/String;"
            )
            | (
                "java/io/PrintWriter",
                "print" | "println",
                "(J)V" | "(Z)V" | "(D)V" | "(C)V" | "()V"
            )
            | (
                "jakarta/servlet/http/HttpServletResponse",
                "sendError",
                "(I)V"
            )
    )
}
