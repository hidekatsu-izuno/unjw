//! Materialize REST parameter collections in the guest so application
//! converters, equality and natural ordering keep Java semantics.
use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Collection {
    List,
    Set,
    SortedSet,
}

impl Collection {
    pub(crate) fn from_descriptor(ty: &str) -> Option<Self> {
        match ty {
            "Ljava/util/List;" => Some(Self::List),
            "Ljava/util/Set;" => Some(Self::Set),
            "Ljava/util/SortedSet;" => Some(Self::SortedSet),
            _ => None,
        }
    }
}

fn singleton(pool: &mut Pool, code: &mut Code) -> Result<()> {
    code.op(&[0x04], 0, 1)?;
    code.indexed(0xbd, pool.class(STRING)?, 1, 1)?;
    code.op(&[0x59, 0x03], 1, 3)
}

pub(super) fn bind(
    kind: Collection,
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    next: &mut u16,
    binding: &Binding,
    converter: Option<u16>,
) -> Result<parameter::Argument> {
    let (implementation, interface_name, wrapper) = match kind {
        Collection::List => ("java/util/ArrayList", "List", "unmodifiableList"),
        Collection::Set => ("java/util/LinkedHashSet", "Set", "unmodifiableSet"),
        Collection::SortedSet => ("java/util/TreeSet", "SortedSet", "unmodifiableSortedSet"),
    };
    let source = *next;
    let values = source + 1;
    let index = source + 2;
    *next += 3;
    if let Input::Path(capture, encoded) = binding.input {
        singleton(pool, code)?;
        path_value(pool, code, capture, encoded)?;
        code.op(&[0x53], 3, 0)?;
    } else {
        let (getter, key) = match &binding.input {
            Input::Query(key) => ("restQueryValues", key),
            Input::EncodedQuery(key) => ("restEncodedQueryValues", key),
            Input::Matrix(key) => ("restMatrixValues", key),
            Input::EncodedMatrix(key) => ("restEncodedMatrixValues", key),
            Input::EncodedForm(key) => ("restEncodedFormValues", key),
            Input::Form(key) => ("restFormValues", key),
            Input::Cookie(key) => ("restCookieValues", key),
            Input::Header(key) => ("restHeaderValues", key),
            _ => unreachable!("not a collection source"),
        };
        code.op(&[0x2b], 0, 1)?;
        literal(pool, code, key)?;
        let get = pool.member(
            10,
            "unjw/internal/ArchiveServletRequest",
            getter,
            "(Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)[Ljava/lang/String;",
        )?;
        code.indexed(0xb8, get, 2, 1)?;
    }
    code.local(0x3a, source, 1, 0)?;
    locals.push(VerificationType::Object(pool.class("[Ljava/lang/String;")?));
    if let Some(default) = &binding.default {
        code.local(0x19, source, 0, 1)?;
        code.op(&[0xbe], 1, 1)?;
        emit_if(code, locals, 0x99, 1, |c| {
            singleton(pool, c)?;
            if converter.is_some() {
                // A missing element lets bind_plan use the converter's
                // cached default, or the text default for built-in parsing.
                c.op(&[0x01], 0, 1)?;
            } else {
                literal(pool, c, default)?;
            }
            c.op(&[0x53], 3, 0)?;
            c.local(0x3a, source, 1, 0)
        })?;
    }
    code.indexed(0xbb, pool.class(implementation)?, 0, 1)?;
    code.op(&[0x59], 1, 2)?;
    code.indexed(
        0xb7,
        pool.member(10, implementation, "<init>", "()V")?,
        1,
        0,
    )?;
    code.local(0x3a, values, 1, 0)?;
    locals.push(VerificationType::Object(pool.class(implementation)?));
    code.op(&[0x03], 0, 1)?;
    code.local(0x36, index, 1, 0)?;
    locals.push(VerificationType::Integer);

    let start = code.position();
    code.add_frames(vec![StackMap {
        offset: start,
        locals: locals.clone(),
        stack: vec![],
    }]);
    code.local(0x15, index, 0, 1)?;
    code.local(0x19, source, 0, 1)?;
    code.op(&[0xbe], 1, 1)?;
    let element = *next;
    emit_if(code, locals, 0xa1, 2, |c| {
        let mut inner = locals.clone();
        c.local(0x19, source, 0, 1)?;
        c.local(0x15, index, 0, 1)?;
        c.op(&[0x32], 2, 1)?;
        c.local(0x3a, element, 1, 0)?;
        *next += 1;
        inner.push(VerificationType::Object(pool.class(STRING)?));
        let converted =
            parameter::bind_plan(pool, c, &mut inner, next, element, binding, converter)?;
        c.local(0x19, values, 0, 1)?;
        converted.load(c)?;
        interface(
            c,
            pool.member(11, "java/util/Collection", "add", "(Ljava/lang/Object;)Z")?,
            2,
            1,
        )?;
        c.op(&[0x57], 1, 0)?;
        c.local(0x15, index, 0, 1)?;
        c.op(&[0x04], 0, 1)?;
        c.op(&[0x60], 2, 1)?;
        c.local(0x36, index, 1, 0)?;
        let jump = c.position();
        c.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
        c.patch_jump(jump, jump + 1, start)
    })?;
    // The loop can be skipped, so its temporary slots are not initialized here.
    locals.extend((element..*next).map(|_| VerificationType::Top));
    let descriptor = format!("(Ljava/util/{interface_name};)Ljava/util/{interface_name};");
    code.local(0x19, values, 0, 1)?;
    code.indexed(
        0xb8,
        pool.member(10, "java/util/Collections", wrapper, &descriptor)?,
        1,
        1,
    )?;
    code.local(0x3a, *next, 1, 0)?;
    locals.push(VerificationType::Object(
        pool.class(&format!("java/util/{interface_name}"))?,
    ));
    *next += 1;
    Ok(parameter::Argument::reference(*next - 1))
}
