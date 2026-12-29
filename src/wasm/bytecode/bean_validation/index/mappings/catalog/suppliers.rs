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
    text.ends_with(".xml") || text.contains("<constraint-mappings")
}

// Track short local aliases backwards. A store kills the previous
// binding of its JVM slot. These are candidate hints only, never proof
// that an XML document is active at run time.
fn consumes(rest: &[(usize, Op)], locals: &HashSet<u16>, follow_return: bool) -> bool {
    let rest = match rest {
        [
            (
                _,
                Op::Field {
                    is_static: true,
                    write: false,
                    field,
                    ..
                },
            ),
            tail @ ..,
        ] if field.descriptor == "Ljava/nio/charset/Charset;" => tail,
        _ => rest,
    };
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
                    "java/lang/Class" | "java/lang/ClassLoader",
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

pub(super) fn collect<R: Read + Seek>(l: &mut Linker<R>, out: &mut BTreeSet<String>) -> bool {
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
                Op::String(units) if !source.root => {
                    if let Ok(text) = String::from_utf16(units)
                        && is_mapping(&text)
                    {
                        source.literals.insert(text);
                    }
                }
                Op::InvokeDynamic(id) if !source.root => {
                    if let Some(text) = templates::recipe(file, *id, l.classes.target_release())
                        && is_mapping(&text)
                    {
                        source.literals.insert(text);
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
        trace |= templates::collect(file, &sources[name], out, l);
    }
    if trace {
        templates::trace_calls(&files, &sources, l.classes.target_release(), out);
        templates::expand_calls(out, l);
    }
    !files.is_empty()
}
