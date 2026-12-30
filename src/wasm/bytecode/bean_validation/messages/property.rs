//! Use virtual dispatch on the declared type when possible. For a getter
//! defined only by a subtype, link public JavaBeans accessors by name and
//! guard each call by the actual receiver type.
use super::*;
use crate::java::classfile::{INTERFACE, MethodRef, SYNTHETIC};
use crate::wasm::bytecode::bean_validation::index::{self, CURRENT, TEMP};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
mod indexed;
use indexed::{Indexed, Key};
use formatter::Arg;

// Only built for paths missing an accessor on their declared type. Keep
// classfile edges and method references on the linker side, never in Wasm.
#[derive(Default)]
pub(in crate::wasm::bytecode) struct GetterIndex {
    children: HashMap<String, Vec<String>>,
    parents: HashMap<String, Vec<String>>,
    accessors: HashMap<String, HashMap<String, MethodRef>>,
}

impl GetterIndex {
    fn build<R: Read + Seek>(l: &mut Linker<R>) -> Rc<Self> {
        if let Some(index) = &l.classes.validation_getters {
            return index.clone();
        }
        let mut result = Self::default();
        result.children = l.classes.bean_subtypes(|file| {
            result.parents.insert(
                file.name.clone(),
                file.super_class
                    .iter()
                    .chain(&file.interfaces)
                    .cloned()
                    .collect(),
            );
            for method in &file.methods {
                if method.access & (PUBLIC | STATIC | SYNTHETIC) != PUBLIC {
                    continue;
                }
                let Some(key) = index::property(&method.name, &method.descriptor) else {
                    continue;
                };
                let by_owner = result.accessors.entry(key).or_default();
                if method.name.starts_with("is") || !by_owner.contains_key(&file.name) {
                    by_owner.insert(
                        file.name.clone(),
                        MethodRef {
                            class: file.name.clone(),
                            name: method.name.clone(),
                            descriptor: method.descriptor.clone(),
                        },
                    );
                }
            }
            // Insert components last so that name() takes precedence over
            // getName(). Match descriptors as well as names to skip bridges.
            if let Some(components) = file.record_components() {
                let slots: HashMap<_, _> = components
                    .iter()
                    .map(|c| (c.name.as_str(), c.descriptor.as_str()))
                    .collect();
                for method in &file.methods {
                    if method.access & (PUBLIC | STATIC | SYNTHETIC) != PUBLIC {
                        continue;
                    }
                    let Some(ty) = method.descriptor.strip_prefix("()") else {
                        continue;
                    };
                    if slots.get(method.name.as_str()) == Some(&ty) {
                        result
                            .accessors
                            .entry(method.name.clone())
                            .or_default()
                            .insert(
                                file.name.clone(),
                                MethodRef {
                                    class: file.name.clone(),
                                    name: method.name.clone(),
                                    descriptor: method.descriptor.clone(),
                                },
                            );
                    }
                }
            }
        });
        // The SDK parent is absent from the application's classfile edges.
        // Object-typed properties must still reach application records.
        if result.children.contains_key("java/lang/Record") {
            result
                .children
                .entry("java/lang/Object".into())
                .or_default()
                .push("java/lang/Record".into());
        }
        let result = Rc::new(result);
        l.classes.validation_getters = Some(result.clone());
        result
    }

    fn inherited(&self, owner: &str, property: &str) -> Option<MethodRef> {
        let entries = self.accessors.get(property)?;
        let mut pending = VecDeque::from([owner]);
        let mut seen = HashSet::new();
        while let Some(name) = pending.pop_front() {
            if !seen.insert(name) {
                continue;
            }
            if let Some(method) = entries.get(name) {
                return Some(method.clone());
            }
            if let Some(parents) = self.parents.get(name) {
                pending.extend(parents.iter().map(String::as_str));
            }
        }
        None
    }
}

#[derive(PartialEq)]
pub(super) struct Property {
    root: String,
    path: Vec<Key>,
}

pub(super) struct Path {
    steps: Vec<Step>,
    pub result: String,
}
enum Step {
    Direct(MethodRef),
    Dynamic(Vec<MethodRef>, Option<Key>),
    Indexed(Indexed),
    Computed(Operand, bool),
}

enum Operand {
    Property(Path),
    Expression(Rc<Arg>),
}

impl Property {
    // Check the outer expression before descending into a computed key.
    // A rejected nested path must not be parsed again as both arithmetic
    // and a predicate at each enclosing level.
    pub(super) fn is_path(text: &str) -> bool {
        let Some(tail) = text.strip_prefix("validatedValue") else {
            return false;
        };
        indexed::is_path(tail)
    }

    pub(super) fn parse_at(
        expr: &str,
        ty: &str,
        attrs: &[(&str, String)],
        annotation: &TemplateAnnotation<'_>,
        depth: u8,
    ) -> Option<Self> {
        let path = indexed::parse(
            expr.trim().strip_prefix("validatedValue")?,
            attrs,
            annotation,
            ty,
            depth,
        )?;
        Some(Self {
            root: ty.to_owned(),
            path,
        })
    }

    pub(super) fn resolve<R: Read + Seek>(&self, l: &mut Linker<R>) -> Option<Path> {
        let mut types = BTreeSet::from([self.root.clone()]);
        let mut steps = vec![];
        for key in &self.path {
            if let Key::Computed(expr) = key {
                // A bare property retains its boxed type. Arithmetic promotes
                // integers to Long, which matters when the receiver is a Map.
                let key = match expr.as_ref() {
                    Arg::Property(path) => Operand::Property(path.resolve(l)?),
                    _ => Operand::Expression(expr.clone()),
                };
                let ty = (types.len() == 1).then(|| types.first().unwrap().as_str());
                let map = ty.is_some_and(|ty| ty == "Ljava/util/Map;");
                let result = ty
                    .and_then(|s| s.strip_prefix('['))
                    .unwrap_or("Ljava/lang/Object;");
                types = BTreeSet::from([result.to_owned()]);
                steps.push(Step::Computed(key, map));
                continue;
            }
            if types.len() == 1
                && let Some((step, ty)) = key.resolve(types.first()?, l)
            {
                steps.push(Step::Indexed(step));
                types = BTreeSet::from([ty]);
                continue;
            }
            let map = types.contains("Ljava/lang/Object;").then(|| key.clone());
            let Key::Name(name) = key else {
                steps.push(Step::Dynamic(vec![], Some(map?)));
                types = BTreeSet::from(["Ljava/lang/Object;".into()]);
                continue;
            };
            let mut methods = vec![];
            let mut direct = types.len() == 1;
            for ty in types {
                let Some(owner) = ty.strip_prefix('L').and_then(|s| s.strip_suffix(';')) else {
                    direct = false;
                    continue;
                };
                if let Some((method, interface)) = getter(owner, name, l) {
                    // A record may implement an interface with getX() while
                    // defining a distinct component x(). Virtual dispatch
                    // alone only considers overrides of the same method.
                    if interface {
                        candidates(owner, name, l, &mut methods, true);
                        direct &= methods.is_empty();
                    }
                    methods.push(method);
                } else {
                    direct = false;
                    candidates(owner, name, l, &mut methods, false);
                }
            }
            if methods.is_empty() && map.is_none() {
                return None;
            }
            // An Object-typed result may reach the same record through
            // both its interface and its superclass.
            if !direct {
                methods.sort_by_key(|m| m.name != *name);
            }
            types = methods
                .iter()
                .map(|m| m.descriptor[2..].to_owned())
                .collect();
            if map.is_some() {
                types.insert("Ljava/lang/Object;".into());
            }
            steps.push(if direct {
                Step::Direct(methods.pop()?)
            } else {
                Step::Dynamic(methods, map)
            });
        }
        let result = if types.len() == 1 {
            types.pop_first()?
        } else {
            "Ljava/lang/Object;".to_owned()
        };
        Some(Path { steps, result })
    }

    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<bool> {
        let Some(steps) = self.resolve(l) else {
            return Ok(false);
        };
        read(steps, l, c)?;
        c.push(W::LocalTee(TEMP));
        interpolation::coerce_text(TEMP, l, c)?;
        Ok(true)
    }
}

// Leave a boxed Java value for predicates and formatter arguments.
// String conversion is a separate step so null and numeric types survive.
pub(super) fn read<R: Read + Seek>(path: Path, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    // EL cannot resolve a property against a null root. In contrast, a
    // null intermediate value short-circuits the rest of the expression.
    nonnull_with(CURRENT, ILLEGAL, l, c);
    c.extend([W::Block(BlockType::Result(PAYLOAD)), W::LocalGet(CURRENT)]);
    for step in path.steps {
        // A null base short-circuits the rest of the path.
        c.extend([
            W::LocalTee(TEMP),
            W::RefIsNull,
            W::If(EMPTY),
            W::RefNull(NULL_REF),
            W::Br(1),
            W::End,
        ]);
        match step {
            Step::Direct(method) => invoke(method, l, c)?,
            Step::Indexed(access) => access.read(l, c)?,
            Step::Computed(key, map) => {
                // Keep the receiver on the Wasm stack while the key path
                // starts at validatedValue and reuses the TEMP local.
                c.push(W::LocalGet(TEMP));
                match key {
                    Operand::Property(path) => read(path, l, c)?,
                    Operand::Expression(expr) => {
                        let start = c.len();
                        if !expr.emit(l, c)? {
                            c.truncate(start);
                            throw(ILLEGAL, l, c);
                        }
                    }
                }
                let get = if map {
                    virtual_call(
                        J(C::Map),
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?
                } else {
                    let engine = l.builtin_instance(B(Engine));
                    static_call(engine, B(Engine), "unjwSubscript", SUBSCRIPT, l)?
                };
                c.push(W::Call(get));
            }
            Step::Dynamic(methods, dynamic_key) => {
                c.push(W::Block(BlockType::Result(PAYLOAD)));
                if let Some(key) = dynamic_key {
                    key.read_dynamic(l, c)?;
                }
                for method in methods {
                    let owner = l.classes.load(&method.class)?;
                    c.push(W::LocalGet(TEMP));
                    l.type_test(owner, c);
                    c.push(W::If(EMPTY));
                    invoke(method, l, c)?;
                    c.extend([W::Br(1), W::End]);
                }
                // The enclosing expression handler restores the original
                // text for a non-null receiver without this property.
                throw(ILLEGAL, l, c);
                c.push(W::End);
            }
        }
    }
    c.push(W::End);
    Ok(())
}

fn invoke<R: Read + Seek>(method: MethodRef, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.push(W::LocalGet(TEMP));
    let owner = l.classes.load(&method.class)?;
    let interface = l.classes.is_interface(owner);
    c.push(W::Call(l.virtual_call(owner, &method, interface)?.0));
    if let Some(primitive) = Primitive::of(method.descriptor.as_bytes()[2]) {
        c.push(W::Call(static_call(
            owner,
            Builtin::Wrapper(primitive),
            "valueOf",
            &primitive.factory_descriptor(),
            l,
        )?));
    }
    Ok(())
}

fn candidates<R: Read + Seek>(
    owner: &str,
    name: &str,
    l: &mut Linker<R>,
    methods: &mut Vec<MethodRef>,
    components_only: bool,
) {
    let graph = GetterIndex::build(l);
    if !graph.accessors.contains_key(name) {
        return;
    }
    let mut pending = VecDeque::from([owner.to_owned()]);
    let mut seen = HashSet::new();
    let mut linked = methods.iter().cloned().collect::<HashSet<_>>();
    while let Some(base) = pending.pop_front() {
        if !seen.insert(base.clone()) {
            continue;
        }
        let candidate = if components_only {
            graph.accessors[name]
                .get(&base)
                .filter(|m| m.name == name)
                .cloned()
        } else {
            graph.inherited(&base, name)
        };
        if base != owner
            && let Some(method) = candidate
        {
            if linked.insert(method.clone()) {
                methods.push(method);
            }
            // Overrides below this declaration use normal virtual dispatch.
            continue;
        }
        if let Some(children) = graph.children.get(&base) {
            pending.extend(children.iter().cloned());
        }
    }
}

fn getter<R: Read + Seek>(
    owner: &str,
    property: &str,
    l: &mut Linker<R>,
) -> Option<(MethodRef, bool)> {
    let mut pending = VecDeque::from([owner.to_owned()]);
    let mut seen = HashSet::new();
    while let Some(name) = pending.pop_front() {
        if !seen.insert(name.clone()) || name == "java/lang/Object" {
            continue;
        }
        let Some(file) = l.classes.bean_file(&name) else {
            continue;
        };
        let component = file
            .record_components()
            .and_then(|items| items.iter().find(|item| item.name == property));
        let accessor = component.and_then(|item| {
            file.methods.iter().find(|m| {
                m.access & (PUBLIC | STATIC | SYNTHETIC) == PUBLIC
                    && m.name == item.name
                    && m.descriptor.strip_prefix("()") == Some(item.descriptor.as_str())
            })
        });
        if let Some(method) = accessor.or_else(|| {
            file.methods
                .iter()
                .filter(|m| {
                    m.access & (PUBLIC | STATIC | SYNTHETIC) == PUBLIC
                        && index::property(&m.name, &m.descriptor).as_deref() == Some(property)
                })
                .min_by_key(|m| !m.name.starts_with("is"))
        }) {
            return Some((
                MethodRef {
                    class: name,
                    name: method.name.clone(),
                    descriptor: method.descriptor.clone(),
                },
                file.access & INTERFACE != 0,
            ));
        }
        pending.extend(file.super_class.iter().chain(&file.interfaces).cloned());
    }
    None
}

#[test]
fn classify_outer_expression_before_parsing_subscripts() {
    assert!(Property::is_path(
        "validatedValue.items[validatedValue.count + 1].name"
    ));
    assert!(Property::is_path(
        "validatedValue.names['key]' += validatedValue.slot]"
    ));
    assert!(Property::is_path("validatedValue . items [ 0 ] . name"));
    for expr in [
        "validatedValue . it ems",
        "validatedValue . items [ 0 ] eq 2",
        "validatedValue . items [ ]",
        "validatedValue",
        "validatedValue.count > 1",
        "validatedValue.items[0] + 1",
        "validatedValue.name += 'suffix'",
        "validatedValue.value eq 'a'",
    ] {
        assert!(!Property::is_path(expr));
    }
}
