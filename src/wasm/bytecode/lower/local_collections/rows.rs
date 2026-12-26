//! A private append-only list of immutable objects can use a column per
//! constructor argument. Reads carry a row number. Identity, writes,
//! callbacks, escaping references and heterogeneous lists reject the plan.
use super::*;
use crate::java::classfile::{FINAL, PRIVATE, STATIC};

pub(super) struct Columns {
    name: String,
    fields: Vec<(String, u32)>,
}

impl Columns {
    pub(super) fn analyze<R: Read + Seek>(
        caller: &ClassFile,
        ops: &[(usize, Op)],
        link: &mut Linker<R>,
        locals: &mut Locals,
    ) -> Option<Self> {
        let method = ops.iter().find_map(|(_, op)| match op {
            Op::Call {
                kind: CallKind::Special,
                method,
                interface: false,
                ..
            } if method.name == "<init>" && method.class != ARRAY => Some(method),
            _ => None,
        })?;
        let id = link.classes.load(&method.class).ok()?;
        if link.agent_searchable(id)
            || link.classes.system_loader().is_some()
            || link.classes.archive_key(id).is_none()
            || !trivial_ctor::is_direct_order_trivial(id, method, false, link)
        {
            return None;
        }
        let ints = link.classes.load("[I").ok()?;
        let file = link.classes.file(id)?;
        // Restrict to the same package and ordinary accessible members.
        if caller.name.rsplit_once('/').map(|v| v.0) != file.name.rsplit_once('/').map(|v| v.0)
            || file.access & FINAL == 0
            || !file.interfaces.is_empty()
            || file
                .methods
                .iter()
                .any(|m| m.name == "<clinit>" || m.name == "<init>" && m.access & PRIVATE != 0)
            || file.fields.len() > 8
            || file
                .fields
                .iter()
                .any(|f| f.access & (FINAL | PRIVATE | STATIC) != FINAL || f.descriptor != "I")
        {
            return None;
        }
        Some(Self {
            name: method.class.clone(),
            fields: file
                .fields
                .iter()
                .map(|f| (f.name.clone(), locals.fresh_typed_ref(ints)))
                .collect(),
        })
    }

    pub(super) fn allocate(&self, cap: u32, ints: u32, code: &mut Instructions) {
        for &(_, column) in &self.fields {
            code.extend([
                W::LocalGet(cap),
                W::ArrayNewDefault(ints),
                W::LocalSet(column),
            ]);
        }
    }
}

pub(super) fn step(s: &mut State, ops: &[(usize, Op)]) -> Option<usize> {
    use Op::*;
    let Some(rows) = &s.rows else { return Some(0) };
    match ops {
        [
            (_, New { name, .. }),
            (
                _,
                Duplicate {
                    width: 1,
                    beneath: 0,
                },
            ),
            ..,
        ] if *name == rows.name => {
            s.stack.push(Pending);
            Some(2)
        }
        [
            (
                _,
                Call {
                    method,
                    kind: CallKind::Special,
                    interface: false,
                    ..
                },
            ),
            (
                _,
                Call {
                    method: add,
                    kind,
                    interface,
                    ..
                },
            ),
            ..,
        ] if method.class == rows.name => {
            if method.name != "<init>"
                || method.descriptor != format!("({})V", "I".repeat(rows.fields.len()))
                || add.name != "add"
                || add.descriptor != "(Ljava/lang/Object;)Z"
                || !matches!(
                    (add.class.as_str(), kind, interface),
                    (LIST, CallKind::Interface(2), true) | (ARRAY, CallKind::Virtual, false)
                )
            {
                return None;
            }
            let n = rows.fields.len();
            s.take(&[Int; 8][..n])?;
            s.take(&[List, Pending])?;
            let list = s.list?;
            let temp = s.locals.fresh_i32();
            s.code.extend([
                W::LocalGet(list.len),
                W::LocalGet(list.capacity),
                W::I32GeU,
                W::BrIf(s.fallback),
            ]);
            for &(_, column) in s.rows.as_ref()?.fields.iter().rev() {
                s.code.extend([
                    W::LocalSet(temp),
                    W::LocalGet(column),
                    W::LocalGet(list.len),
                    W::LocalGet(temp),
                    W::ArraySet(s.ints),
                ]);
            }
            for slot in [list.len, list.version] {
                s.code.extend([
                    W::LocalGet(slot),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(slot),
                ]);
            }
            s.code.push(W::I32Const(1));
            s.stack.push(Int);
            Some(2)
        }
        [
            (
                _,
                Cast {
                    class, test: false, ..
                },
            ),
            ..,
        ] if *class == rows.name && s.stack.last() == Some(&Row) => Some(1),
        [
            (
                _,
                Field {
                    field,
                    write: false,
                    is_static: false,
                    ..
                },
            ),
            ..,
        ] if field.class == rows.name && field.descriptor == "I" => {
            let column = rows.fields.iter().find(|f| f.0 == field.name)?.1;
            s.take(&[Row])?;
            let i = wide(s.locals);
            s.code.extend([
                W::LocalSet(i),
                W::LocalGet(column),
                W::LocalGet(i),
                W::I32WrapI64,
                W::ArrayGet(s.ints),
            ]);
            s.stack.push(Int);
            Some(1)
        }
        _ => Some(0),
    }
}
