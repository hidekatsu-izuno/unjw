//! ServletContainerInitializer callbacks before listener and component startup.

pub(super) mod websocket;

use std::io::{Read, Seek};

use anyhow::{Context, Result, ensure};
use wasm_encoder::{BlockType, Instruction as W};

use crate::{
    java::classfile::MethodRef,
    wasm::{
        bytecode::{
            classes::OBJECT,
            collections,
            documents::virtual_call,
            exceptions::Builtin,
            link::{CONSTRUCTOR, Linker, NULL_REF},
        },
        http::BinaryInitializer,
    },
};

use super::{Class, deployment::GuestInstance, emit};

pub(super) const ON_STARTUP: &str = "(Ljava/util/Set;Ljakarta/servlet/ServletContext;)V";

#[derive(Default)]
pub(super) struct Plan {
    entries: Vec<Entry>,
    callback: Option<u32>,
    set: Option<ClassSet>,
}

struct Entry {
    instance: GuestInstance,
    handles: Vec<u32>,
}

struct ClassSet {
    class: u32,
    init: u32,
    add: u32,
}

impl Plan {
    pub fn new<R: Read + Seek>(
        registrations: Vec<BinaryInitializer>,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        if registrations.is_empty() {
            return Ok(Self::default());
        }
        let api = linker
            .classes
            .load_builtin(Builtin::Servlet(Class::Initializer));
        let mut entries = Vec::with_capacity(registrations.len());
        for registration in registrations {
            let instance =
                GuestInstance::new(&registration.class, None, linker).with_context(|| {
                    format!(
                        "{}: creating ServletContainerInitializer {}",
                        registration.location, registration.class
                    )
                })?;
            ensure!(
                linker.classes.is_assignable(instance.class, api),
                "{}: {} does not implement jakarta.servlet.ServletContainerInitializer",
                registration.location,
                registration.class,
            );
            // Optional dependencies can prevent some candidates from loading.
            let mut handles = Vec::new();
            for name in registration.handles {
                if let Ok(class) = linker.classes.load(&name) {
                    handles.push(linker.class_mirror(class).1);
                }
            }
            entries.push(Entry { instance, handles });
        }
        let set = if entries.iter().any(|entry| !entry.handles.is_empty()) {
            Some(ClassSet::new(linker)?)
        } else {
            None
        };
        Ok(Self {
            entries,
            callback: Some(emit::virtual_method(
                OBJECT,
                Class::Initializer,
                "onStartup",
                ON_STARTUP,
                linker,
            )?),
            set,
        })
    }

    pub fn start(&self, context: u32, code: &mut Vec<W<'static>>) {
        let Some(callback) = self.callback else {
            return;
        };
        for entry in &self.entries {
            let instance = &entry.instance;
            code.extend([
                W::GlobalGet(instance.global),
                W::RefIsNull,
                W::If(BlockType::Empty),
            ]);
            instance.create(0, code);
            code.extend([W::GlobalSet(instance.global), W::GlobalGet(instance.global)]);
            if let Some(set) = self.set.as_ref().filter(|_| !entry.handles.is_empty()) {
                set.emit(&entry.handles, code);
            } else {
                code.push(W::RefNull(NULL_REF));
            }
            code.extend([W::GlobalGet(context), W::Call(callback), W::End]);
        }
    }
}

impl ClassSet {
    fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let set = Builtin::Collections(collections::Class::LinkedHashSet);
        let class = linker.builtin_instance(set);
        let init = linker
            .construct(
                OBJECT,
                &MethodRef {
                    class: set.name().into(),
                    name: CONSTRUCTOR.into(),
                    descriptor: "()V".into(),
                },
                class,
                class,
            )?
            .context("LinkedHashSet constructor for HandlesTypes matches")?;
        let add = virtual_call(
            Builtin::Collections(collections::Class::Set),
            "add",
            "(Ljava/lang/Object;)Z",
            linker,
        )?;
        Ok(Self { class, init, add })
    }

    fn emit(&self, handles: &[u32], code: &mut Vec<W<'static>>) {
        const MATCHES: u32 = 4;
        code.extend([
            W::StructNewDefault(self.class),
            W::LocalTee(MATCHES),
            W::Call(self.init),
        ]);
        for class in handles {
            code.extend([
                W::LocalGet(MATCHES),
                W::Call(*class),
                W::Call(self.add),
                W::Drop,
            ]);
        }
        code.push(W::LocalGet(MATCHES));
    }
}
