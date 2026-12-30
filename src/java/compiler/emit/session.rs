//! CDI and provider-visible schema for a deployment that opts into the store.
//! Lifecycle and persistence methods are native declarations. The Servlet
//! linker emits their Wasm bodies directly, without a Java adapter library.
use super::{
    classfile::{self, ClassHeader, Code, Member, Pool},
    servlet,
};
use crate::java::{
    binary_archive::session_store::{LISTENER, SNAPSHOT},
    classfile::{AnnotationValue, NATIVE, PRIVATE, PUBLIC, RuntimeAnnotation},
};
use anyhow::Result;

fn annotation(name: &str, value: Option<&str>) -> RuntimeAnnotation {
    let mut result = RuntimeAnnotation {
        descriptor: format!("Ljakarta/{name};"),
        elements: Default::default(),
    };
    if let Some(value) = value {
        result.elements.insert(
            "value".into(),
            AnnotationValue::String(value.encode_utf16().collect()),
        );
    }
    result
}

fn member(access: u16, name: &str, descriptor: &str) -> Member {
    Member {
        access,
        name: name.into(),
        descriptor: descriptor.into(),
        body: None,
        parameters: vec![],
        signature: None,
        exceptions: vec![],
        annotations: Default::default(),
    }
}

fn schema(
    name: &str,
    interfaces: &[String],
    annotations: &[RuntimeAnnotation],
    fields: &[Member],
    hooks: &[(&str, &str)],
    prefix: Option<&str>,
) -> Result<Vec<u8>> {
    let mut pool = Pool::default();
    let parent = "java/lang/Object";
    let constructor = if let Some(prefix) = prefix {
        // Only constant field initializers and the Object constructor are
        // needed for a normal container-created injection target.
        let mut code = Code::default();
        code.op(&[0x2a], 0, 1)?;
        code.indexed(0xb7, pool.member(10, parent, "<init>", "()V")?, 1, 0)?;
        code.op(&[0x2a], 0, 1)?;
        servlet::literal(&mut pool, &mut code, prefix)?;
        code.indexed(
            0xb5,
            pool.member(9, name, "prefix", "Ljava/lang/String;")?,
            2,
            0,
        )?;
        code.op(&[0xb1], 0, 0)?;
        servlet::method("<init>", code, 1)?
    } else {
        servlet::subclass_constructor(&mut pool, parent)?
    };
    let mut methods = vec![constructor];
    methods.extend(hooks.iter().map(|(n, d)| member(PUBLIC | NATIVE, n, d)));
    classfile::write(
        pool,
        ClassHeader {
            source_file: None,
            name,
            superclass: Some(parent),
            interfaces,
            signature: None,
            record: None,
            permits: None,
            inner_classes: &[],
            enclosing: None,
            nest_host: None,
            nest_members: &[],
            major: 61,
            access: PUBLIC | 0x20,
            runtime_binding: false,
            field_constants: None,
            visible_annotations: annotations,
            invisible_annotations: &[],
            annotation_defaults: None,
            type_annotations: None,
        },
        fields,
        &methods,
    )
}

pub(crate) fn declarations(namespace: &str, bean: Option<&str>) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut template = member(0, "template", "Ljakarta/nosql/Template;");
    let annotations = &mut template.annotations.declaration.visible;
    annotations.push(annotation("inject/Inject", None));
    if let Some(bean) = bean {
        annotations.push(annotation("inject/Named", Some(bean)));
    }
    let listener = schema(
        LISTENER,
        &[
            "jakarta/servlet/ServletRequestListener".into(),
            "jakarta/servlet/http/HttpSessionListener".into(),
        ],
        &[],
        &[
            template,
            member(PRIVATE, "prefix", "Ljava/lang/String;"),
            member(PRIVATE, "stopping", "Z"),
            member(PRIVATE, "removed", "Ljava/util/HashSet;"),
        ],
        &[
            (
                "load",
                "(Ljakarta/servlet/http/HttpServletRequest;)Lunjw/internal/session/Snapshot;",
            ),
            (
                "requestDestroyed",
                "(Ljakarta/servlet/ServletRequestEvent;)V",
            ),
            ("save", "(Ljakarta/servlet/http/HttpSession;)V"),
            ("remove", "(Ljakarta/servlet/http/HttpSession;Z)V"),
            (
                "sessionDestroyed",
                "(Ljakarta/servlet/http/HttpSessionEvent;)V",
            ),
            ("stopping", "()V"),
        ],
        Some(&format!("{namespace}:")),
    )?;
    let fields: Vec<_> = [
        ("key", "Ljava/lang/String;"),
        ("created", "J"),
        ("accessed", "J"),
        ("saved", "J"),
        ("interval", "I"),
        ("attributes", "Ljava/lang/String;"),
    ]
    .into_iter()
    .map(|(name, desc)| {
        let mut field = member(PUBLIC, name, desc);
        field.annotations.declaration.visible.push(annotation(
            if name == "key" {
                "nosql/Id"
            } else {
                "nosql/Column"
            },
            None,
        ));
        field
    })
    .collect();
    let snapshot = schema(
        SNAPSHOT,
        &[],
        &[annotation("nosql/Entity", Some("unjw_sessions"))],
        &fields,
        &[
            ("creationTime", "()J"),
            ("accessTime", "()J"),
            ("timeout", "()I"),
            ("apply", "(Ljakarta/servlet/http/HttpSession;)V"),
        ],
        None,
    )?;
    Ok((listener, snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::{JavaVersion, classfile::ClassFile};

    #[test]
    fn adapter_methods_have_no_java_implementation() -> Result<()> {
        for bean in [None, Some("redis")] {
            let (listener, snapshot) = declarations("shop", bean)?;
            for (bytes, expected, hooks) in [(listener, LISTENER, 6), (snapshot, SNAPSHOT, 4)] {
                let file = ClassFile::read(&bytes, JavaVersion::Java17, false)?;
                assert_eq!(file.name, expected);
                assert_eq!(file.methods.len(), hooks + 1);
                for method in &file.methods {
                    if method.name == "<init>" {
                        assert!(method.code.is_some());
                    } else {
                        assert_ne!(method.access & NATIVE, 0);
                        assert!(method.code.is_none());
                    }
                }
            }
        }
        Ok(())
    }
}
