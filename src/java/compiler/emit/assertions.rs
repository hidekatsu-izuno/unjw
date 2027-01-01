//! JVM assertion storage and initialization for source compilation.

use std::{cell::Cell, collections::HashSet};

use anyhow::Result;

use super::{
    ClassOutput, FINAL, JavaVersion, STATIC, SYNTHETIC,
    classfile::{self, ClassHeader, Code, InnerClass, Member, Pool},
};

const DEFAULT_FIELD: &str = "$assertionsDisabled";

#[derive(Clone)]
pub(super) struct Flag {
    pub(super) owner: String,
    root: String,
    name: String,
    used: Cell<bool>,
}

impl Flag {
    pub(super) fn new(root: &str, owner: &str) -> Self {
        Self {
            owner: owner.into(),
            root: root.into(),
            name: DEFAULT_FIELD.into(),
            used: Cell::new(false),
        }
    }

    pub(super) fn avoid_field_names(&mut self, fields: &HashSet<&str>) {
        while fields.contains(self.name.as_str()) {
            self.name.push('$');
        }
    }

    fn reference(&self, pool: &mut Pool) -> Result<u16> {
        pool.member(9, &self.owner, &self.name, "Z")
    }

    pub(super) fn disabled(&self, pool: &mut Pool, code: &mut Code) -> Result<()> {
        self.used.set(true);
        code.indexed(0xb2, self.reference(pool)?, 0, 1) // getstatic
    }

    pub(super) fn used(&self) -> bool {
        self.used.get()
    }

    pub(super) fn field(&self) -> Member {
        Member {
            annotations: Default::default(),
            exceptions: Vec::new(),
            signature: None,
            access: STATIC | FINAL | SYNTHETIC,
            name: self.name.clone(),
            descriptor: "Z".into(),
            body: None,
            parameters: Vec::new(),
        }
    }

    pub(super) fn initialize(&self, class: &str, pool: &mut Pool) -> Result<Code> {
        let mut code = Code::default();
        if self.owner == class {
            let root = pool.class(&self.root)?;
            let desired = pool.member(10, "java/lang/Class", "desiredAssertionStatus", "()Z")?;
            code.indexed(0x13, root, 0, 1)?; // ldc_w
            code.indexed(0xb6, desired, 1, 1)?; // invokevirtual
            code.op(&[0x04], 0, 1)?; // iconst_1
            code.op(&[0x82], 2, 1)?; // ixor
            code.indexed(0xb3, self.reference(pool)?, 1, 0)?; // putstatic
        } else {
            // Initialize the shared holder when an interface using it initializes.
            code.indexed(0xb2, self.reference(pool)?, 0, 1)?; // getstatic
            code.op(&[0x57], 1, 0)?; // pop
        }
        Ok(code)
    }
}

pub(super) fn holder_name(root: &str, declared: &HashSet<&str>) -> String {
    (1..)
        .map(|index| format!("{root}${index}"))
        .find(|name| !declared.contains(name.as_str()))
        .expect("unused assertion holder name")
        .replace('.', "/")
}

pub(super) fn holder_entry(name: &str) -> InnerClass {
    InnerClass {
        class: name.into(),
        owner: None,
        simple_name: None,
        access: STATIC,
    }
}

pub(super) fn write_holder(
    name: String,
    root: &str,
    source_index: usize,
    release: JavaVersion,
) -> Result<ClassOutput> {
    let mut pool = Pool::default();
    let flag = Flag::new(root, &name);
    let mut code = flag.initialize(&name, &mut pool)?;
    code.op(&[0xb1], 0, 0)?; // return
    let initializer = Member {
        annotations: Default::default(),
        exceptions: Vec::new(),
        signature: None,
        access: STATIC,
        name: "<clinit>".into(),
        descriptor: "()V".into(),
        body: Some(code.body(0, Vec::new(), Vec::new())?),
        parameters: Vec::new(),
    };
    let bytes = classfile::write(
        pool,
        ClassHeader {
            source_file: None,
            name: &name,
            superclass: Some("java/lang/Object"),
            interfaces: &[],
            signature: None,
            record: None,
            permits: None,
            inner_classes: &[holder_entry(&name)],
            enclosing: Some(&crate::java::classfile::EnclosingMethod {
                class: root.into(),
                method: None,
            }),
            nest_host: (release >= JavaVersion::Java11).then_some(root),
            nest_members: &[],
            major: 44 + release.release(),
            access: SYNTHETIC | 0x0020, // ACC_SUPER
            runtime_binding: false,
            field_constants: None,
            visible_annotations: &[],
            invisible_annotations: &[],
            annotation_defaults: None,
            type_annotations: None,
        },
        &[flag.field()],
        &[initializer],
    )?;
    Ok(ClassOutput {
        header: false,
        internal_name: name,
        source_index,
        bytes,
    })
}
