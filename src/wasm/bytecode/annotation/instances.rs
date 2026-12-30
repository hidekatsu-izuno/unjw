//! AOT implementations of annotation interfaces and their captured values.

mod text;
pub(in crate::wasm::bytecode) use text::literal;

use std::{
    collections::HashMap,
    io::{Read, Seek},
    rc::Rc,
};

use anyhow::{Context, Result, bail, ensure};
use wasm_encoder::{BlockType, HeapType, Instruction as W};

use crate::java::classfile::{
    ABSTRACT, ANNOTATION, AnnotationMetadata, AnnotationValue, ENUM, FieldRef, MethodRef, Number,
    PUBLIC, RuntimeAnnotation,
};

use super::{Class, presence};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    arrays::Helper as ArrayHelper,
    boxing::Primitive,
    classes::{Classes, OBJECT},
    documents::{field, virtual_call},
    exceptions::Builtin,
    link::{Linker, NULL_REF},
    reflection::{Kind, Type},
    streams,
};

#[derive(Default)]
pub(in crate::wasm::bytecode) struct Instances {
    by_annotation: HashMap<u32, u32>,
    proxies: HashMap<u32, Rc<Proxy>>,
    incomplete: HashMap<(u32, Vec<usize>), u32>,
    policies: HashMap<u32, (bool, bool)>,
}

pub(in crate::wasm::bytecode) struct Proxy {
    class: u32,
    annotation: u32,
    mirror: u32,
    elements: Rc<[Element]>,
    missing: Vec<usize>,
    container: Option<String>,
}

struct Element {
    name: String,
    descriptor: String,
    result: Value,
    default: Option<AnnotationValue>,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Method {
    AnnotationType,
    Element(usize),
    Equals,
    Hash,
    ToString,
}

impl Instances {
    pub(in crate::wasm::bytecode) fn proxy(&self, class: u32) -> Option<&Rc<Proxy>> {
        self.proxies.get(&class)
    }

    fn ensure_proxy<R: Read + Seek>(
        &mut self,
        owner: u32,
        linker: &mut Linker<R>,
    ) -> Result<Rc<Proxy>> {
        if let Some(class) = self.by_annotation.get(&owner) {
            return Ok(Rc::clone(&self.proxies[class]));
        }
        let mut container = None;
        let declarations = if let Some(file) = linker.classes.file(owner) {
            for annotation in file.runtime_annotations(|descriptor| {
                descriptor == "Ljava/lang/annotation/Repeatable;"
            })? {
                if let Some(AnnotationValue::Class(descriptor)) = annotation.elements.get("value") {
                    container = Some(class_name(descriptor)?.to_owned());
                }
            }
            file.methods
                .iter()
                .filter(|method| method.access & (PUBLIC | ABSTRACT) == PUBLIC | ABSTRACT)
                .map(|method| {
                    Ok((
                        method.name.clone(),
                        method.descriptor.clone(),
                        file.annotation_default(method)?,
                    ))
                })
                .collect::<Result<Vec<_>>>()?
        } else {
            let builtin = linker
                .classes
                .builtin(owner)
                .context("annotation interface metadata")?;
            if let Builtin::Annotation(Class::Jakarta(class)) = builtin {
                container = class.container().map(|c| c.name().to_owned());
            }
            super::super::declarations::members(
                builtin,
                Kind::Method,
                linker.classes.target_release(),
            )
            .into_iter()
            .filter(|(access, _)| access & (PUBLIC | ABSTRACT) == PUBLIC | ABSTRACT)
            .map(|(_, method)| {
                let default = platform_default(builtin, &method.name);
                (method.name, method.descriptor, default)
            })
            .collect()
        };
        let elements = declarations
            .into_iter()
            .map(|(name, descriptor, default)| {
                let descriptor = descriptor
                    .strip_prefix("()")
                    .context("invalid annotation element descriptor")?;
                let result =
                    super::super::field_type(descriptor, |name| linker.classes.load(name))?;
                Ok(Element {
                    name,
                    descriptor: descriptor.to_owned(),
                    result,
                    default,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let captures: Vec<_> = elements
            .iter()
            .map(|element| element.result)
            .chain([Value::Ref(OBJECT)])
            .collect();
        let serializable = linker.classes.load_builtin(Builtin::Serializable);
        let class =
            linker
                .classes
                .define_hidden(owner, "Annotation", vec![owner, serializable], &captures);
        linker.register_annotation_instance(class);
        let proxy = Rc::new(Proxy {
            class,
            annotation: owner,
            mirror: linker.class_mirror(owner).1,
            elements: elements.into(),
            missing: Vec::new(),
            container,
        });
        self.by_annotation.insert(owner, class);
        self.proxies.insert(class, Rc::clone(&proxy));
        Ok(proxy)
    }

    pub(super) fn default_value<R: Read + Seek>(
        &mut self,
        owner: u32,
        name: &str,
        descriptor: &str,
        linker: &mut Linker<R>,
    ) -> Result<Option<Vec<W<'static>>>> {
        if linker.classes.access(owner) & ANNOTATION == 0 {
            return Ok(None);
        }
        let value = if let Some(file) = linker.classes.file(owner) {
            let Some(method) = file
                .methods
                .iter()
                .find(|method| method.name == name && method.descriptor == descriptor)
            else {
                return Ok(None);
            };
            file.annotation_default(method)?
        } else {
            linker
                .classes
                .builtin(owner)
                .and_then(|builtin| platform_default(builtin, name))
        };
        let Some(value) = value else { return Ok(None) };
        let descriptor = descriptor
            .strip_prefix("()")
            .context("invalid annotation element descriptor")?;
        let ty = super::super::field_type(descriptor, |name| linker.classes.load(name))?;
        let mut code = Vec::new();
        self.value(descriptor, ty, &value, linker, &mut code, 0)?;
        if !ty.is_reference() {
            let primitive = Primitive::of(descriptor.as_bytes()[0])
                .context("invalid annotation element type")?;
            code.push(W::Call(linker.wrapper_factory(primitive)));
        }
        Ok(Some(code))
    }

    pub(in crate::wasm::bytecode) fn unwrap_repeatable<R: Read + Seek>(
        &self,
        classes: &Classes<R>,
    ) -> Body {
        let mut code = Vec::new();
        let mut proxies: Vec<_> = self.proxies.values().collect();
        proxies.sort_by_key(|proxy| proxy.class);
        for proxy in proxies {
            let Some(container) = proxy
                .container
                .as_deref()
                .and_then(|name| classes.loaded(name))
                .and_then(|annotation| self.by_annotation.get(&annotation))
                .and_then(|class| self.proxies.get(class))
            else {
                continue;
            };
            let descriptor = format!("[L{};", classes.name(proxy.annotation));
            let Some(value) = container
                .elements
                .iter()
                .position(|element| element.name == "value" && element.descriptor == descriptor)
            else {
                continue;
            };
            code.extend([
                W::LocalGet(0),
                W::Call(proxy.mirror),
                W::RefEq,
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(container.class)),
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            field(container.class, value as u32, 1, &mut code);
            code.extend([W::Return, W::End]);
        }
        code.extend([W::RefNull(NULL_REF), W::End]);
        Body::new([], code)
    }

    /// Locate an annotation type without making an optional classpath
    /// dependency necessary just to reflect the declaring executable.
    pub(in crate::wasm::bytecode) fn declaration<R: Read + Seek>(
        &mut self,
        annotation: &RuntimeAnnotation,
        linker: &mut Linker<R>,
    ) -> Result<Option<u32>> {
        let name = class_name(&annotation.descriptor)?;
        let Ok(owner) = linker.classes.load(name) else {
            return Ok(None);
        };
        if linker.classes.access(owner) & ANNOTATION == 0 {
            return Ok(None);
        }
        Ok(self.policy(owner, linker)?.0.then_some(owner))
    }

    pub(super) fn policy<R: Read + Seek>(
        &mut self,
        owner: u32,
        linker: &Linker<R>,
    ) -> Result<(bool, bool)> {
        if let Some(&policy) = self.policies.get(&owner) {
            return Ok(policy);
        }
        let metadata = if let Some(file) = linker.classes.file(owner) {
            Some(AnnotationMetadata::read(
                file.runtime_annotations(|_| true)?,
            ))
        } else if let Some(Builtin::Annotation(class)) = linker.classes.builtin(owner) {
            presence::platform_metadata(class, linker.classes.target_release())
        } else {
            None
        };
        let policy = metadata.map_or((false, false), |metadata| {
            (metadata.runtime, metadata.inherited)
        });
        self.policies.insert(owner, policy);
        Ok(policy)
    }

    pub(in crate::wasm::bytecode) fn emit_instance<R: Read + Seek>(
        &mut self,
        owner: u32,
        annotation: &RuntimeAnnotation,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        self.instance(owner, annotation, linker, code, 0, &[])
    }

    // Some runtime-created annotations carry values supplied by the application.
    // Their accessors and the captured printable form must use the same locals.
    pub(in crate::wasm::bytecode) fn emit_with_values<R: Read + Seek>(
        &mut self,
        owner: u32,
        annotation: &RuntimeAnnotation,
        runtime_values: &[(&str, u32)],
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        self.instance(owner, annotation, linker, code, 0, runtime_values)
    }

    fn instance<R: Read + Seek>(
        &mut self,
        owner: u32,
        annotation: &RuntimeAnnotation,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
        depth: usize,
        runtime_values: &[(&str, u32)],
    ) -> Result<()> {
        ensure!(depth < 128, "recursive annotation element defaults");
        let proxy = self.ensure_proxy(owner, linker)?;
        // A declaration can gain required members after a client was compiled.
        // Give each incomplete shape its own accessors, leaving the common path
        // free of per-access tests and exception constructors.
        let mut missing = Vec::new();
        for (index, element) in proxy.elements.iter().enumerate() {
            if let Some((_, slot)) = runtime_values
                .iter()
                .find(|(name, _)| *name == element.name)
            {
                ensure!(
                    matches!(
                        element.descriptor.as_str(),
                        "B" | "S"
                            | "C"
                            | "I"
                            | "J"
                            | "F"
                            | "D"
                            | "Z"
                            | "Ljava/lang/String;"
                            | "Ljava/lang/Class;"
                            | "[Ljakarta/validation/constraints/Pattern$Flag;"
                    ) || (element.descriptor.starts_with('[')
                        && matches!(
                            annotation.elements.get(&element.name),
                            Some(AnnotationValue::Array(_))
                        ))
                        || matches!(annotation.elements.get(&element.name),
                        Some(crate::java::classfile::AnnotationValue::Enum { descriptor, .. }) if descriptor == &element.descriptor),
                    "unexpected runtime annotation member"
                );
                code.push(W::LocalGet(*slot));
                continue;
            }
            let Some(value) = annotation
                .elements
                .get(&element.name)
                .or(element.default.as_ref())
            else {
                missing.push(index);
                continue;
            };
            self.value(
                &element.descriptor,
                element.result,
                value,
                linker,
                code,
                depth,
            )?;
        }
        self.render_text(owner, annotation, linker, code, depth, runtime_values)?;
        let class = if missing.is_empty() {
            proxy.class
        } else {
            let key = (owner, missing);
            if let Some(&class) = self.incomplete.get(&key) {
                class
            } else {
                let captures: Vec<_> = proxy
                    .elements
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| key.1.binary_search(index).is_err())
                    .map(|(_, element)| element.result)
                    .chain([Value::Ref(OBJECT)])
                    .collect();
                let serializable = linker.classes.load_builtin(Builtin::Serializable);
                let class = linker.classes.define_hidden(
                    owner,
                    "Annotation",
                    vec![owner, serializable],
                    &captures,
                );
                linker.register_annotation_instance(class);
                self.proxies.insert(
                    class,
                    Rc::new(Proxy {
                        class,
                        annotation: owner,
                        mirror: proxy.mirror,
                        elements: Rc::clone(&proxy.elements),
                        container: proxy.container.clone(),
                        missing: key.1.clone(),
                    }),
                );
                self.incomplete.insert(key, class);
                class
            }
        };
        code.push(W::StructNew(class));
        linker.register_reflection_object(class, code);
        Ok(())
    }

    fn value<R: Read + Seek>(
        &mut self,
        descriptor: &str,
        ty: Value,
        value: &AnnotationValue,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
        depth: usize,
    ) -> Result<()> {
        use AnnotationValue::*;
        let instruction = match (value, descriptor) {
            (Integer(value), "I") => W::I32Const(*value),
            (Narrow(b'B', value), "B") => W::I32Const(i32::from(*value as i8)),
            (Narrow(b'S', value), "S") => W::I32Const(i32::from(*value as i16)),
            (Narrow(b'C', value), "C") => W::I32Const(i32::from(*value as u16)),
            (Boolean(value), "Z") => W::I32Const(i32::from(*value)),
            (Long(value), "J") => W::I64Const(*value),
            (Float(bits), "F") => Value::literal(Number::Float(*bits)).1,
            (Double(bits), "D") => Value::literal(Number::Double(*bits)).1,
            (String(units), "Ljava/lang/String;") => W::Call(linker.string_literal(units).1),
            (Class(descriptor), "Ljava/lang/Class;") => {
                let mut text = descriptor.as_str();
                let kind = Type::parse(&mut text, linker)?;
                ensure!(text.is_empty(), "invalid annotation class literal");
                W::Call(kind.mirror(linker))
            }
            (
                Enum {
                    descriptor: enum_descriptor,
                    name,
                },
                descriptor,
            ) if enum_descriptor == descriptor => enum_constant(descriptor, name, linker, code)?,
            (Annotation(annotation), descriptor) if annotation.descriptor == descriptor => {
                let nested = linker.classes.load(class_name(descriptor)?)?;
                ensure!(
                    linker.classes.access(nested) & ANNOTATION != 0,
                    "nested annotation has an invalid type"
                );
                return self.instance(nested, annotation, linker, code, depth + 1, &[]);
            }
            (Array(values), descriptor) if descriptor.starts_with('[') => {
                let Value::Ref(array) = ty else {
                    bail!("annotation array has an invalid type")
                };
                let component = &descriptor[1..];
                let element =
                    super::super::field_type(component, |name| linker.classes.load(name))?;
                for value in values {
                    self.value(component, element, value, linker, code, depth)?;
                }
                W::ArrayNewFixed {
                    array_type_index: array,
                    array_size: values.len() as u32,
                }
            }
            _ => bail!("annotation element value does not match {descriptor}"),
        };
        code.push(instruction);
        Ok(())
    }
}

pub(in crate::wasm::bytecode) fn enum_constant<R: Read + Seek>(
    descriptor: &str,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<W<'static>> {
    let class = class_name(descriptor)?;
    let enum_id = linker.classes.load(class)?;
    ensure!(
        linker.classes.access(enum_id) & ENUM != 0,
        "annotation constant type is not an enum"
    );
    let reference = FieldRef {
        class: class.into(),
        name: name.to_owned(),
        descriptor: descriptor.into(),
    };
    let current = MethodRef {
        class: class.into(),
        name: "<clinit>".into(),
        descriptor: "()V".into(),
    };
    let slot = linker.field(enum_id, &current, &reference, true, false)?;
    code.push(W::Call(linker.initialize(slot.owner)));
    Ok(W::GlobalGet(slot.index))
}

fn class_name(descriptor: &str) -> Result<&str> {
    descriptor
        .strip_prefix('L')
        .and_then(|name| name.strip_suffix(';'))
        .context("invalid annotation type descriptor")
}

pub(in crate::wasm::bytecode) fn platform_default(
    builtin: Builtin,
    name: &str,
) -> Option<AnnotationValue> {
    match (builtin, name) {
        (Builtin::Annotation(Class::Jakarta(class)), name) => class.default_value(name),
        (Builtin::Annotation(Class::ProcessingGenerated), "date" | "comments")
        | (Builtin::Annotation(Class::Deprecated), "since") => {
            Some(AnnotationValue::String(Vec::new()))
        }
        (Builtin::Annotation(Class::Deprecated), "forRemoval") => {
            Some(AnnotationValue::Boolean(false))
        }
        (Builtin::Annotation(Class::BeanProperty), "bound") => Some(AnnotationValue::Boolean(true)),
        (
            Builtin::Annotation(Class::BeanProperty),
            "expert" | "hidden" | "preferred" | "required" | "visualUpdate",
        ) => Some(AnnotationValue::Boolean(false)),
        (Builtin::Annotation(Class::BeanProperty), "enumerationValues") => {
            Some(AnnotationValue::Array(Vec::new()))
        }
        (Builtin::Annotation(Class::BeanProperty | Class::JavaBean), "description")
        | (Builtin::Annotation(Class::JavaBean), "defaultProperty" | "defaultEventSet") => {
            Some(AnnotationValue::String(Vec::new()))
        }
        (Builtin::Annotation(Class::BeanTransient | Class::MXBean), "value") => {
            Some(AnnotationValue::Boolean(true))
        }
        _ => None,
    }
}

impl Proxy {
    fn slot(&self, index: usize) -> Option<u32> {
        self.missing
            .binary_search(&index)
            .err()
            .map(|before| (index - before) as u32)
    }

    pub(in crate::wasm::bytecode) fn dispatches(
        &self,
    ) -> impl Iterator<Item = (&str, String, Method)> {
        [
            (
                "annotationType",
                "()Ljava/lang/Class;",
                Method::AnnotationType,
            ),
            ("equals", "(Ljava/lang/Object;)Z", Method::Equals),
            ("hashCode", "()I", Method::Hash),
            ("toString", "()Ljava/lang/String;", Method::ToString),
        ]
        .into_iter()
        .map(|(name, descriptor, method)| (name, descriptor.into(), method))
        .chain(self.elements.iter().enumerate().map(|(index, element)| {
            (
                element.name.as_str(),
                format!("(){}", element.descriptor),
                Method::Element(index),
            )
        }))
    }

    pub(in crate::wasm::bytecode) fn method(&self, method: &MethodRef) -> Option<Method> {
        if method.name == "annotationType" && method.descriptor == "()Ljava/lang/Class;" {
            return Some(Method::AnnotationType);
        }
        match (method.name.as_str(), method.descriptor.as_str()) {
            ("equals", "(Ljava/lang/Object;)Z") => return Some(Method::Equals),
            ("hashCode", "()I") => return Some(Method::Hash),
            ("toString", "()Ljava/lang/String;") => return Some(Method::ToString),
            _ => {}
        }
        let descriptor = method.descriptor.strip_prefix("()")?;
        self.elements
            .iter()
            .position(|element| element.name == method.name && element.descriptor == descriptor)
            .map(Method::Element)
    }

    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        &self,
        method: Method,
        linker: &mut Linker<R>,
    ) -> Result<(Signature, Body)> {
        let mut params = vec![Value::Ref(self.class)];
        let mut code = Vec::new();
        let mut locals = Vec::new();
        let result = match method {
            Method::AnnotationType => {
                code.push(W::Call(self.mirror));
                Value::Ref(linker.builtin_instance(Builtin::Class))
            }
            Method::Element(index) => {
                let element = &self.elements[index];
                if let Some(slot) = self.slot(index) {
                    field(self.class, slot, 0, &mut code);
                    if element.descriptor.starts_with('[') {
                        code.push(W::Call(linker.array_helper(ArrayHelper::Clone)));
                    }
                } else {
                    locals.push(super::super::exceptions::PAYLOAD);
                    super::errors::missing(
                        self.class,
                        self.mirror,
                        &element.name,
                        linker,
                        &mut code,
                    )?;
                }
                element.result
            }
            Method::Equals => {
                params.push(Value::Ref(OBJECT));
                self.equals(linker, &mut code)?;
                Value::Int
            }
            Method::Hash => {
                self.hash(linker, &mut code)?;
                Value::Int
            }
            Method::ToString => {
                locals = self.text(linker, &mut code)?;
                Value::Ref(linker.runtime_string())
            }
        };
        code.push(W::End);
        Ok((
            Signature {
                params,
                result: Some(result),
            },
            Body::new(locals, code),
        ))
    }

    fn equals<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::RefEq,
            W::If(BlockType::Empty),
            W::I32Const(1),
            W::Return,
            W::End,
            W::LocalGet(1),
        ]);
        if self.missing.is_empty() {
            linker.type_test(self.annotation, code);
        } else {
            code.push(W::RefTestNonNull(HeapType::Concrete(self.class)));
        }
        return_false_if_zero(code);
        for (index, element) in self.elements.iter().enumerate() {
            let Some(slot) = self.slot(index) else {
                continue;
            };
            field(self.class, slot, 0, code);
            code.push(W::LocalGet(1));
            let getter = MethodRef {
                class: linker.classes.name(self.annotation).into(),
                name: element.name.clone(),
                descriptor: format!("(){}", element.descriptor),
            };
            code.push(W::Call(
                linker.virtual_call(self.annotation, &getter, true)?.0,
            ));
            let descriptor = element.descriptor.as_str();
            if let Some(array) = array_argument(descriptor) {
                code.push(W::Call(static_call(
                    Builtin::Streams(streams::Class::Arrays),
                    "equals",
                    &format!("({array}{array})Z"),
                    linker,
                )?));
            } else if element.result.is_reference() {
                code.push(W::Call(static_call(
                    Builtin::Objects,
                    "equals",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                    linker,
                )?));
            } else if matches!(descriptor, "F" | "D") {
                let primitive = Primitive::of(descriptor.as_bytes()[0]).unwrap();
                code.extend([
                    W::Call(static_call(
                        Builtin::Wrapper(primitive),
                        "compare",
                        &format!("({descriptor}{descriptor})I"),
                        linker,
                    )?),
                    W::I32Eqz,
                ]);
            } else {
                code.push(if descriptor == "J" {
                    W::I64Eq
                } else {
                    W::I32Eq
                });
            }
            return_false_if_zero(code);
        }
        code.push(W::I32Const(1));
        Ok(())
    }

    fn hash<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        code.push(W::I32Const(0));
        for (index, element) in self.elements.iter().enumerate() {
            let Some(slot) = self.slot(index) else {
                continue;
            };
            let name_hash = element.name.encode_utf16().fold(0_i32, |hash, unit| {
                hash.wrapping_mul(31).wrapping_add(i32::from(unit))
            });
            code.push(W::I32Const(127_i32.wrapping_mul(name_hash)));
            field(self.class, slot, 0, code);
            let descriptor = element.descriptor.as_str();
            let hash = if let Some(array) = array_argument(descriptor) {
                static_call(
                    Builtin::Streams(streams::Class::Arrays),
                    "hashCode",
                    &format!("({array})I"),
                    linker,
                )?
            } else if element.result.is_reference() {
                virtual_call(Builtin::Object, "hashCode", "()I", linker)?
            } else {
                let primitive = Primitive::of(descriptor.as_bytes()[0]).unwrap();
                static_call(
                    Builtin::Wrapper(primitive),
                    "hashCode",
                    &format!("({descriptor})I"),
                    linker,
                )?
            };
            code.extend([W::Call(hash), W::I32Xor, W::I32Add]);
        }
        Ok(())
    }
}

fn array_argument(descriptor: &str) -> Option<&str> {
    descriptor.strip_prefix('[').map(|component| {
        if component.starts_with('L') {
            "[Ljava/lang/Object;"
        } else {
            descriptor
        }
    })
}

fn static_call<R: Read + Seek>(
    class: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        OBJECT,
        &MethodRef {
            class: class.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

fn return_false_if_zero(code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
}
