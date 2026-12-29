//! Link XML names from the same invocation of a helper. The resulting
//! templates are candidates only and never replace the application's code.
use super::*;
use crate::java::classfile::{Literal, Method, STATIC};
use crate::wasm::bytecode::{
    Signature, concat,
    decode::{self, Op},
};
use std::collections::BTreeMap;

enum Argument {
    Name(usize),
    Number(&'static str),
}

struct Template {
    recipe: String,
    args: Vec<Argument>,
    arity: usize,
}

// The short expression forms below cover parameter loads and Class.getName().
// Do not guess names produced by a virtual call or a computed expression.
fn operand<'a>(ops: &mut &'a [(usize, Op)]) -> Option<&'a Op> {
    let (last, rest) = ops.split_last()?;
    *ops = rest;
    let mut op = &last.1;
    if let Op::Call { method, .. } = op
        && method.class == "java/lang/Class"
        && method.name == "getName"
        && method.descriptor == "()Ljava/lang/String;"
    {
        let (last, rest) = ops.split_last()?;
        *ops = rest;
        op = &last.1;
    }
    Some(op)
}

fn template(
    file: &ClassFile,
    method: &Method,
    mut ops: &[(usize, Op)],
    id: u16,
    release: u16,
) -> Option<Template> {
    let site = file.dynamic_call(id).ok()?;
    if !concat::is_bootstrap(&site, release) || site.bootstrap.name != "makeConcatWithConstants" {
        return None;
    }
    let [index] = site.arguments else { return None };
    let Literal::String(raw) = file.literal(*index).ok()? else {
        return None;
    };
    let recipe = String::from_utf16(&raw).ok()?;
    if !recipe.contains("<constraint-mappings") || recipe.contains('\u{2}') {
        return None;
    }
    let signature = Signature::parse(&method.descriptor, |_| Ok(0)).ok()?;
    let mut slot = usize::from(method.access & STATIC == 0);
    let mut params = BTreeMap::new();
    for (i, ty) in signature.params.iter().enumerate() {
        params.insert(slot, i);
        slot += ty.slots();
    }
    let mut args = Vec::new();
    for (at, _) in recipe.rmatch_indices('\u{1}') {
        let (prefix, tail) = (&recipe[..at], &recipe[at + 1..]);
        let op = operand(&mut ops)?;
        if let Some(number) = numeric(prefix, tail) {
            if !matches!(op, Op::Load(..) | Op::Constant(_) | Op::String(_)) {
                return None;
            }
            args.push(Argument::Number(number));
        } else {
            attribute(prefix, tail)?;
            let Op::Load(_, local) = op else { return None };
            args.push(Argument::Name(*params.get(&usize::from(*local))?));
        }
    }
    if !args.iter().any(|a| matches!(a, Argument::Name(_))) {
        return None;
    }
    args.reverse();
    Some(Template {
        recipe,
        args,
        arity: signature.params.len(),
    })
}

impl Template {
    fn instantiate(&self, mut ops: &[(usize, Op)]) -> Option<String> {
        let mut values = vec![None; self.arity];
        for value in values.iter_mut().rev() {
            *value = match operand(&mut ops)? {
                Op::String(s) => Some(String::from_utf16(s).ok()?),
                Op::ClassLiteral { name, .. } => Some(name.replace('/', ".")),
                Op::Load(..) | Op::Constant(_) | Op::Null => None,
                _ => return None,
            };
        }
        let mut pieces = self.recipe.split('\u{1}');
        let mut xml = pieces.next()?.to_owned();
        for arg in &self.args {
            match arg {
                Argument::Name(i) => {
                    let name = values[*i].as_deref()?;
                    if !valid_name(name) {
                        return None;
                    }
                    xml.push_str(name);
                }
                Argument::Number(n) => xml.push_str(n),
            }
            xml.push_str(pieces.next()?);
        }
        Some(xml)
    }
}

pub(super) fn collect<R: Read + Seek>(
    file: &ClassFile,
    callers: &BTreeSet<String>,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    let mut recipes = BTreeMap::new();
    let release = l.classes.target_release();
    for method in &file.methods {
        let Some(body) = &method.code else { continue };
        if !body.bytes.contains(&0xba) {
            continue;
        }
        let Ok(ops) = decode::instructions(file, &body.bytes) else {
            continue;
        };
        for (i, (_, op)) in ops.iter().enumerate() {
            if let Op::InvokeDynamic(id) = op
                && let Some(item) = template(file, method, &ops[..i], *id, release)
            {
                recipes
                    .entry((method.name.as_str(), method.descriptor.as_str()))
                    .or_insert_with(Vec::new)
                    .push(item);
            }
        }
    }
    if recipes.is_empty() {
        return;
    }
    let mut scan = |caller: &ClassFile| {
        for method in &caller.methods {
            let Some(body) = &method.code else { continue };
            let Ok(ops) = decode::instructions(caller, &body.bytes) else {
                continue;
            };
            for (i, (_, op)) in ops.iter().enumerate() {
                if let Op::Call { method, .. } = op
                    && method.class == file.name
                    && let Some(choices) =
                        recipes.get(&(method.name.as_str(), method.descriptor.as_str()))
                {
                    out.extend(choices.iter().filter_map(|t| t.instantiate(&ops[..i])));
                }
            }
        }
    };
    scan(file);
    for name in callers {
        if let Some(caller) = l.classes.bean_file(name) {
            scan(&caller);
        }
    }
}
