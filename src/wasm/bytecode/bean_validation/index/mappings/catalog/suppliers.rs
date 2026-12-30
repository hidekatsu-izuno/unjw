//! Discover helpers used to produce a mapping stream. Walk method edges
//! iteratively, keeping unrelated overloads out of the additional XML set.
use super::*;
use crate::java::classfile::{ClassFile, Method, MethodRef};
use crate::wasm::bytecode::decode::{self, Op};
use std::collections::{HashSet, VecDeque};

#[derive(Default)]
pub(super) struct Source {
    pub(super) root: bool,
    pub(super) literals: BTreeSet<String>,
    pub(super) roles: BTreeMap<String, BTreeSet<String>>,
    methods: BTreeMap<String, BTreeSet<String>>,
}

impl Source {
    pub(super) fn includes(&self, method: &Method) -> bool {
        self.root
            || self
                .methods
                .get(&method.name)
                .is_some_and(|set| set.contains(&method.descriptor))
    }
}

fn is_mapping(text: &str) -> bool {
    text.ends_with(".xml") || mapping_literal(text)
}

// Track short local aliases backwards. A store kills the previous
// binding of its JVM slot. These are candidate hints only, never proof
// that an XML document is active at run time.
fn consumes(rest: &[(usize, Op)], locals: &HashSet<u16>, follow_return: bool) -> bool {
    // A charset argument is evaluated between the XML supplier and
    // String.getBytes. Check the overload before skipping an operand.
    if let [(_, argument), (_, Op::Call { method, .. }), ..] = rest
        && method.class == "java/lang/String"
        && method.name == "getBytes"
    {
        let descriptor = match method.descriptor.as_str() {
            "(Ljava/lang/String;)[B" => "Ljava/lang/String;",
            "(Ljava/nio/charset/Charset;)[B" => "Ljava/nio/charset/Charset;",
            _ => return false,
        };
        return match argument {
            Op::Load(..) => true,
            Op::String(_) => descriptor == "Ljava/lang/String;",
            Op::Field {
                is_static: true,
                write: false,
                field,
                ..
            } => field.descriptor == descriptor,
            _ => false,
        };
    }
    if let [
        (_, Op::Load(..) | Op::String(_)),
        (_, Op::Load(..) | Op::String(_)),
        (_, Op::Call { method, .. }),
        ..,
    ] = rest
        && method.class == "java/lang/String"
        && method.name == "replace"
    {
        return true;
    }
    match rest.first() {
        Some((_, Op::Store(_, slot))) => locals.contains(slot),
        Some((_, Op::Return(Some(_)))) => follow_return,
        Some((_, Op::Call { method, .. })) => matches!(
            (method.class.as_str(), method.name.as_str()),
            ("java/lang/String", "getBytes")
                | ("java/io/ByteArrayInputStream", "<init>")
                | (
                    "java/lang/Class" | "java/lang/ClassLoader" | "java/lang/Module",
                    "getResourceAsStream"
                )
        ),
        _ => false,
    }
}

fn supplier(
    target: &MethodRef,
    rest: &[(usize, Op)],
    locals: &HashSet<u16>,
    follow_return: bool,
) -> bool {
    if target.class.starts_with("java/") || target.class.starts_with("jdk/") {
        return false;
    }
    let Some((_, result)) = target.descriptor.split_once(')') else {
        return false;
    };
    match result {
        "Ljava/io/InputStream;" | "Ljava/io/ByteArrayInputStream;" => true,
        "Ljava/lang/String;" | "[B" => consumes(rest, locals, follow_return),
        _ => false,
    }
}

// A Class constant is assigned in <clinit>, not in ConstantValue. Retain
// edges only for static final Class fields and exact no-argument getters.
#[derive(Clone)]
enum ClassSource {
    Literal(String),
    Member(MethodRef),
}

impl ClassSource {
    fn from_op(op: &Op) -> Option<Self> {
        match op {
            Op::ClassLiteral { name, .. } => Some(Self::Literal(name.clone())),
            Op::Field {
                field,
                is_static: true,
                write: false,
                ..
            } if field.descriptor == "Ljava/lang/Class;" => Some(Self::Member(field.clone())),
            Op::Call {
                method,
                kind: decode::CallKind::Static,
                ..
            } if method.descriptor == "()Ljava/lang/Class;" => Some(Self::Member(method.clone())),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct ClassConstants {
    fields: BTreeMap<String, BTreeMap<String, ClassSource>>,
    resolved: std::collections::HashMap<MethodRef, Option<String>>,
}

impl ClassConstants {
    pub(super) fn read<R: Read + Seek>(&mut self, op: &Op, l: &mut Linker<R>) -> Option<&str> {
        let Op::Field {
            field,
            is_static: true,
            write: false,
            ..
        } = op
        else {
            return None;
        };
        if field.descriptor != "Ljava/lang/Class;" {
            return None;
        }
        self.resolve(field, l)
    }

    pub(super) fn getter<R: Read + Seek>(
        &mut self,
        target: &MethodRef,
        l: &mut Linker<R>,
    ) -> Option<&str> {
        if target.descriptor != "()Ljava/lang/Class;" {
            return None;
        }
        self.resolve(target, l)
    }

    // FieldRef and MethodRef use the same key. The JVM descriptor distinguishes
    // the two even if they have the same owner and name. Mark before walking
    // the edge so mixed field/getter cycles terminate without recursion.
    fn resolve<R: Read + Seek>(&mut self, target: &MethodRef, l: &mut Linker<R>) -> Option<&str> {
        if self.resolved.contains_key(target) {
            return self.resolved.get(target)?.as_deref();
        }
        let mut current = target.clone();
        let mut path = Vec::new();
        let value = loop {
            if let Some(value) = self.resolved.get(&current) {
                break value.clone();
            }
            if current.class.starts_with("java/") || current.class.starts_with("jdk/") {
                break None;
            }
            self.resolved.insert(current.clone(), None);
            path.push(current.clone());
            let source = if current.descriptor == "Ljava/lang/Class;" {
                let fields = self.fields.entry(current.class.clone()).or_insert_with(|| {
                    l.classes
                        .bean_file(&current.class)
                        .and_then(|file| Self::assignments(&file, &current.class))
                        .unwrap_or_default()
                });
                fields.get(&current.name).cloned()
            } else {
                l.classes
                    .bean_file(&current.class)
                    .and_then(|file| Self::returned(&file, &current))
            };
            match source {
                Some(ClassSource::Literal(name)) => break Some(name),
                Some(ClassSource::Member(next)) => current = next,
                None => break None,
            }
        };
        if let Some(name) = value {
            for key in path {
                self.resolved.insert(key, Some(name.clone()));
            }
        }
        self.resolved.get(target)?.as_deref()
    }

    fn returned(file: &ClassFile, current: &MethodRef) -> Option<ClassSource> {
        let body = file
            .methods
            .iter()
            .find(|m| {
                m.name == current.name
                    && m.descriptor == current.descriptor
                    && m.access & crate::java::classfile::STATIC != 0
            })?
            .code
            .as_ref()?;
        if !body.handlers.is_empty() {
            return None;
        }
        let ops = decode::instructions(file, &body.bytes).ok()?;
        let [(_, source), (_, Op::Return(Some(_)))] = ops.as_slice() else {
            return None;
        };
        ClassSource::from_op(source)
    }

    fn assignments(file: &ClassFile, owner: &str) -> Option<BTreeMap<String, ClassSource>> {
        use crate::java::classfile::{FINAL, STATIC};
        let body = file
            .methods
            .iter()
            .find(|m| m.name == "<clinit>")?
            .code
            .as_ref()?;
        let ops = decode::instructions(file, &body.bytes).ok()?;
        let mut joins: HashSet<_> = ops.iter().flat_map(|(_, op)| op.targets()).collect();
        joins.extend(body.handlers.iter().map(|h| h.target));
        let mut values = BTreeMap::new();
        let mut written = HashSet::new();
        for (i, (pc, op)) in ops.iter().enumerate() {
            let Op::Field {
                field,
                is_static: true,
                write: true,
                ..
            } = op
            else {
                continue;
            };
            if field.class != owner || field.descriptor != "Ljava/lang/Class;" {
                continue;
            }
            if !written.insert(&field.name) {
                values.remove(&field.name);
                continue;
            }
            if !joins.contains(pc)
                && let Some((_, op)) = ops[..i].last()
                && let Some(source) = ClassSource::from_op(op)
                && file.fields.iter().any(|f| {
                    f.name == field.name
                        && f.descriptor == field.descriptor
                        && f.access & (STATIC | FINAL) == (STATIC | FINAL)
                })
            {
                values.insert(field.name.clone(), source);
            }
        }
        Some(values)
    }
}

// The XML supplier can choose a group or payload through an application
// helper. Follow Class-returning static calls by exact descriptor only, with
// a local visited set so a cycle cannot leak names into other suppliers.
fn role_literals<R: Read + Seek>(
    ops: &[(usize, Op)],
    constants: &mut ClassConstants,
    l: &mut Linker<R>,
) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut pending = Vec::new();
    let mut seen = HashSet::new();
    let mut inspect = |ops: &[(usize, Op)], pending: &mut Vec<MethodRef>, l: &mut Linker<R>| {
        for (_, op) in ops {
            match op {
                Op::ClassLiteral { name, .. }
                    if !name.starts_with('[') && !name.starts_with("java/") =>
                {
                    names.insert(name.clone());
                }
                Op::Field { .. } => {
                    if let Some(name) = constants.read(op, l)
                        && !name.starts_with('[')
                        && !name.starts_with("java/")
                    {
                        names.insert(name.to_owned());
                    }
                }
                Op::Call {
                    kind: decode::CallKind::Static,
                    method,
                    ..
                } if method.descriptor.ends_with(")Ljava/lang/Class;")
                    && !method.class.starts_with("java/")
                    && !method.class.starts_with("jdk/")
                    && seen.insert(method.clone()) =>
                {
                    pending.push(method.clone());
                }
                _ => {}
            }
        }
    };
    inspect(ops, &mut pending, l);
    while let Some(target) = pending.pop() {
        if let Some(file) = l.classes.bean_file(&target.class)
            && let Some(body) = file
                .methods
                .iter()
                .find(|m| m.name == target.name && m.descriptor == target.descriptor)
                .and_then(|m| m.code.as_ref())
            && let Ok(helper) = decode::instructions(&file, &body.bytes)
        {
            inspect(&helper, &mut pending, l);
        }
    }
    names
}

pub(super) fn collect<R: Read + Seek>(
    l: &mut Linker<R>,
    out: &mut BTreeSet<String>,
    scalars: &mut Scalars,
) -> bool {
    let mut constants = ClassConstants::default();
    let mut sources = BTreeMap::<String, Source>::new();
    let mut files = BTreeMap::<String, Rc<ClassFile>>::new();
    let mut queue = VecDeque::new();
    for name in l.classes.classpath_class_names() {
        if let Some(file) = l.classes.bean_file(&name)
            && file.registers_validation_mapping()
        {
            sources.entry(name.clone()).or_default().root = true;
            queue.extend(file.validation_stream_suppliers());
            // The caller may construct the stream itself from bytes or
            // text supplied by a different class.
            for method in &file.methods {
                if method
                    .code
                    .as_ref()
                    .is_some_and(|body| body.bytes.iter().any(|b| matches!(*b, 0xb6..=0xba)))
                {
                    queue.push_back(MethodRef {
                        class: name.clone(),
                        name: method.name.clone(),
                        descriptor: method.descriptor.clone(),
                    });
                }
            }
            files.insert(name, file);
        }
    }
    let mut trace = false;
    let mut visited = HashSet::new();
    while let Some(target) = queue.pop_front() {
        let source = sources.entry(target.class.clone()).or_default();
        if !visited.insert(target.clone()) {
            continue;
        }
        let file = match files.entry(target.class.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let Some(file) = l.classes.bean_file(&target.class) else {
                    continue;
                };
                if file.methods.iter().any(|m| m.name == "<clinit>") {
                    queue.push_back(MethodRef {
                        class: target.class.clone(),
                        name: "<clinit>".into(),
                        descriptor: "()V".into(),
                    });
                }
                entry.insert(file)
            }
        };
        let Some(body) = file
            .methods
            .iter()
            .find(|m| m.name == target.name && m.descriptor == target.descriptor)
            .and_then(|m| m.code.as_ref())
        else {
            continue;
        };
        let Ok(ops) = decode::instructions(file, &body.bytes) else {
            continue;
        };
        templates::resources::collect(
            file,
            &ops,
            body.handlers.iter().map(|h| h.target),
            l.classes.target_release(),
            out,
        );
        source
            .methods
            .entry(target.name)
            .or_default()
            .insert(target.descriptor);
        let mut roles = None;
        let mut locals = HashSet::new();
        for (i, (_, op)) in ops.iter().enumerate().rev() {
            // At the store the preceding expression can still use this
            // slot. Drop it only after examining that expression.
            match op {
                Op::Call { method, .. }
                    if method.class == "java/lang/String" && method.name == "replace" =>
                {
                    trace = true;
                }
                Op::Load(_, slot) if consumes(&ops[i + 1..], &locals, !source.root) => {
                    locals.insert(*slot);
                }
                Op::Call { method, .. }
                    if supplier(method, &ops[i + 1..], &locals, !source.root) =>
                {
                    queue.push_back(method.clone());
                }
                Op::String(_) | Op::InvokeDynamic(_) => {
                    let text = match op {
                        Op::String(units) if !source.root || units.contains(&(b'%' as u16)) => {
                            String::from_utf16(units).ok()
                        }
                        Op::InvokeDynamic(id) => {
                            templates::recipe(file, *id, l.classes.target_release())
                        }
                        _ => None,
                    };
                    if let Some(text) = text.filter(|text| is_mapping(text)) {
                        // A branch can select a Class before getName(). Keep its
                        // candidates scoped to this method and this XML literal.
                        if (text.contains("groups>")
                            || text.contains("payload>")
                            || text.contains("convert-group")
                            || text.contains("validated-by"))
                            && text.contains(['%', '\u{1}'])
                        {
                            let names =
                                roles.get_or_insert_with(|| role_literals(&ops, &mut constants, l));
                            source
                                .roles
                                .entry(text.clone())
                                .or_default()
                                .extend(names.iter().cloned());
                        }
                        if !source.root {
                            source.literals.insert(text);
                        }
                    }
                }
                _ => {}
            }
            if let Some((_, Op::Store(_, slot))) = ops.get(i + 1) {
                locals.remove(slot);
            }
        }
    }
    for (name, file) in &files {
        trace |= templates::collect(file, &sources[name], out, l, scalars);
    }
    if trace {
        templates::trace_calls(&files, &sources, l, &mut constants, out);
    }
    !files.is_empty()
}
