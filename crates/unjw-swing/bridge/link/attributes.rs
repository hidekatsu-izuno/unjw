//! Attribute identity, inherited lookups and user-provided AttributeSet dispatch.
use super::*;
use unjw_swing::api::attributes::{
    ADD, ALL, ATTR, BOOL, CONTAINS, EMPTY_SET, GET, HAS, KEYS, MUT, NAMES, PAINT, PARENT, SET,
    SIMPLE, STORE, STR, STYLE, VALUE,
};
const E: BlockType = BlockType::Empty;
const TABLE: &str = "java/util/LinkedHashMap";
const ITER: &str = "java/util/Enumeration";
const COLL: &str = "java/util/Collections";
const BUILD: &str = "java/lang/StringBuilder";
const OBJECT_GET: &str = "()Ljava/lang/Object;";
fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
    key: &str,
    ty: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: owner.into(),
            name: key.into(),
            descriptor: ty.into(),
        },
        true,
        m.name == "<clinit>" && m.class == owner,
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let owner = m.class.as_str();
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ATTR | MUT | ITER))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! value {
        ($k:expr) => {{
            let id = l.classes.load(STYLE)?;
            c.extend([
                Call(l.initialize(id)),
                GlobalGet(global(l, class, m, STYLE, $k, VALUE)?),
            ]);
        }};
    }
    macro_rules! table {
        () => {
            field(
                class,
                read_slot(l, class, m, SIMPLE, "table", STORE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! new {
        ($t:expr,$i:expr) => {{
            let id = l.allocate(class, $t)?;
            let init = l
                .construct(class, &method($t, "<init>", "()V"), id, id)?
                .context("text attributes")?;
            c.extend([l.new_object(id), LocalTee($i), Call(init)]);
        }};
    }
    if owner == ATTR {
        for k in ["NameAttribute", "ResolveAttribute"] {
            value!(k);
            c.push(GlobalSet(global(l, class, m, ATTR, k, VALUE)?));
        }
    } else if owner == STYLE {
        match key {
            "<clinit>" => {
                locals.push(PAYLOAD);
                for &(name, repr, kind, _) in KEYS {
                    let ty = l.allocate(class, kind)?;
                    c.extend([
                        l.new_object(ty),
                        LocalTee(0),
                        cast(class),
                        lit!(repr),
                        store(class, slot(l, class, m, STYLE, "representation", STR)?),
                        LocalGet(0),
                        GlobalSet(global(l, class, m, STYLE, name, VALUE)?),
                    ]);
                }
                for (alias, name) in [("Family", "FontFamily"), ("Size", "FontSize")] {
                    c.extend([
                        GlobalGet(global(l, class, m, STYLE, name, VALUE)?),
                        GlobalSet(global(l, class, m, STYLE, alias, VALUE)?),
                    ]);
                }
            }
            "toString" => {
                nonnull(0, l, &mut c);
                field(
                    class,
                    read_slot(l, class, m, STYLE, "representation", STR)?,
                    0,
                    &mut c,
                );
            }
            _ => {
                nonnull(0, l, &mut c);
                let suffix = key
                    .trim_start_matches("get")
                    .trim_start_matches("set")
                    .trim_start_matches("is");
                let &(name, repr, _, ty) = KEYS
                    .iter()
                    .find(|(name, _, _, _)| name.trim_end_matches("Attribute") == suffix)
                    .context("text style key")?;
                let wrapper = match ty {
                    "I" => Some(("java/lang/Integer", "intValue")),
                    "Z" => Some(("java/lang/Boolean", "booleanValue")),
                    "F" => Some(("java/lang/Float", "floatValue")),
                    _ => None,
                };
                if key.starts_with("set") {
                    if matches!(suffix, "Component" | "Icon") {
                        c.extend([
                            LocalGet(0),
                            lit!("$ename"),
                            lit!(repr),
                            call!(MUT, "addAttribute", ADD),
                        ]);
                    }
                    c.push(LocalGet(0));
                    value!(name);
                    c.push(LocalGet(1));
                    if let Some((base, _)) = wrapper {
                        c.push(stat!(base, "valueOf", &format!("({ty})L{base};")));
                    }
                    c.push(call!(MUT, "addAttribute", ADD));
                } else {
                    locals.push(PAYLOAD);
                    c.push(LocalGet(0));
                    value!(name);
                    c.extend([
                        call!(ATTR, "getAttribute", GET),
                        LocalTee(1),
                        RefIsNull,
                        If(E),
                    ]);
                    match ty {
                        "I" | "Z" => c.push(I32Const(if name == "FontSize" { 12 } else { 0 })),
                        "F" => c.push(F32Const(0f32.into())),
                        STR => c.push(lit!("Monospaced")),
                        PAINT => {
                            let color = "java/awt/Color";
                            let id = l.classes.load(color)?;
                            c.extend([
                                Call(l.initialize(id)),
                                GlobalGet(global(l, class, m, color, "black", PAINT)?),
                            ]);
                        }
                        _ => c.push(RefNull(NULL_REF)),
                    }
                    c.extend([Return, End, LocalGet(1)]);
                    let target = wrapper.map_or_else(|| &ty[1..ty.len() - 1], |(t, _)| t);
                    let expected = l.classes.load(target)?;
                    l.checked_cast(expected, 1, &mut c);
                    if let Some((base, unbox)) = wrapper {
                        c.push(call!(base, unbox, &format!("(){ty}")));
                    }
                }
            }
        }
    } else if key == "<clinit>" {
        locals.push(PAYLOAD);
        new!(EMPTY_SET, 0);
        c.extend([
            LocalGet(0),
            GlobalSet(global(l, class, m, SIMPLE, "EMPTY", SET)?),
        ]);
    } else {
        nonnull(0, l, &mut c);
        if key == "equals" {
            let id = l.classes.load(ATTR)?;
            c.push(LocalGet(1));
            l.type_test(id, &mut c);
            c.extend([
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(owner, "isEqual", HAS),
            ]);
        } else if owner == EMPTY_SET {
            match key {
                "<init>" => {}
                "copyAttributes" => c.push(LocalGet(0)),
                "isEqual" | "containsAttributes" => {
                    c.extend([LocalGet(1), call!(ATTR, "getAttributeCount", "()I"), I32Eqz])
                }
                "getAttributeNames" => c.push(stat!(COLL, "emptyEnumeration", NAMES)),
                "getResolveParent" | "getAttribute" => c.push(RefNull(NULL_REF)),
                _ => c.push(I32Const(0)),
            }
        } else {
            let temp = 1 + l.signature(d)?.params.len() as u32;
            match key {
                "<init>" => {
                    locals.push(PAYLOAD);
                    new!(TABLE, temp);
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(temp),
                        store(class, slot(l, class, m, SIMPLE, "table", STORE)?),
                    ]);
                    if d == ALL {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            call!(SIMPLE, "addAttributes", ALL),
                        ]);
                    }
                }
                "isEmpty" | "getAttributeCount" | "hashCode" => {
                    table!();
                    c.push(call!(
                        TABLE,
                        if key == "getAttributeCount" {
                            "size"
                        } else {
                            key
                        },
                        d
                    ));
                }
                "isDefined" => {
                    table!();
                    c.extend([LocalGet(1), call!(TABLE, "containsKey", BOOL)]);
                }
                "getAttributeNames" => {
                    table!();
                    c.extend([
                        call!(TABLE, "keySet", "()Ljava/util/Set;"),
                        stat!(
                            COLL,
                            "enumeration",
                            "(Ljava/util/Collection;)Ljava/util/Enumeration;"
                        ),
                    ]);
                }
                "addAttribute" => {
                    table!();
                    c.extend([
                        LocalGet(1),
                        LocalGet(2),
                        call!(
                            TABLE,
                            "put",
                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        Drop,
                    ]);
                }
                "removeAttribute" => {
                    table!();
                    c.extend([LocalGet(1), call!(TABLE, "remove", GET), Drop]);
                }
                "setResolveParent" => {
                    c.push(LocalGet(0));
                    value!("ResolveAttribute");
                    c.extend([LocalGet(1), call!(SIMPLE, "addAttribute", ADD)]);
                }
                "getResolveParent" => {
                    table!();
                    value!("ResolveAttribute");
                    c.push(call!(TABLE, "get", GET));
                    locals.push(PAYLOAD);
                    let id = l.classes.load(ATTR)?;
                    l.checked_cast(id, temp, &mut c);
                }
                "getAttribute" => {
                    locals.push(PAYLOAD);
                    table!();
                    c.extend([
                        LocalGet(1),
                        call!(TABLE, "get", GET),
                        LocalTee(2),
                        RefIsNull,
                        If(E),
                        LocalGet(0),
                        call!(SIMPLE, "getResolveParent", PARENT),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        LocalGet(1),
                        call!(ATTR, "getAttribute", GET),
                        Return,
                        End,
                        End,
                        LocalGet(2),
                    ]);
                }
                "containsAttribute" => {
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        call!(SIMPLE, "getAttribute", GET),
                        LocalSet(3),
                        LocalGet(2),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        LocalGet(3),
                        call!("java/lang/Object", "equals", BOOL),
                        Return,
                        End,
                        LocalGet(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        I32Const(0),
                        Return,
                        End,
                        LocalGet(0),
                        LocalSet(3),
                        Loop(E),
                        LocalGet(3),
                        LocalGet(1),
                        call!(ATTR, "isDefined", BOOL),
                        If(E),
                        I32Const(1),
                        Return,
                        End,
                        LocalGet(3),
                        call!(ATTR, "getResolveParent", PARENT),
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        BrIf(0),
                        End,
                        I32Const(0),
                    ]);
                }
                "copyAttributes" => c.extend([LocalGet(0), call!(SIMPLE, "clone", OBJECT_GET)]),
                "clone" => {
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalGet(0),
                        Call(l.object_clone()),
                        LocalTee(1),
                        cast(class),
                    ]);
                    table!();
                    c.extend([
                        call!(TABLE, "clone", OBJECT_GET),
                        store(class, slot(l, class, m, SIMPLE, "table", STORE)?),
                        LocalGet(1),
                    ]);
                }
                "addAttributes" | "containsAttributes" | "removeAttributes" | "isEqual"
                | "toString" => {
                    let equal = key == "isEqual";
                    let text = key == "toString";
                    let source = if equal || text { 0 } else { 1 };
                    let names = temp;
                    let name = temp + 1;
                    let buffer = temp + 2;
                    let val = temp + 3;
                    locals.extend([PAYLOAD; 4]);
                    if text {
                        new!(BUILD, buffer);
                    }
                    if equal {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            RefEq,
                            If(E),
                            I32Const(1),
                            Return,
                            End,
                            LocalGet(0),
                            call!(SIMPLE, "getAttributeCount", "()I"),
                            LocalGet(1),
                            call!(ATTR, "getAttributeCount", "()I"),
                            I32Ne,
                            If(E),
                            I32Const(0),
                            Return,
                            End,
                        ]);
                    }
                    if key == "removeAttributes" && d == ALL {
                        c.extend([LocalGet(0), LocalGet(1), RefEq, If(E)]);
                        table!();
                        c.extend([call!(TABLE, "clear", "()V"), Return, End]);
                    }
                    c.push(LocalGet(source));
                    let enumeration = d == "(Ljava/util/Enumeration;)V";
                    if !enumeration {
                        c.push(call!(ATTR, "getAttributeNames", NAMES));
                    }
                    c.extend([
                        LocalSet(names),
                        Block(E),
                        Loop(E),
                        LocalGet(names),
                        call!(ITER, "hasMoreElements", "()Z"),
                        I32Eqz,
                        BrIf(1),
                        LocalGet(names),
                        call!(ITER, "nextElement", OBJECT_GET),
                        LocalSet(name),
                    ]);
                    if equal {
                        c.extend([
                            LocalGet(1),
                            LocalGet(name),
                            call!(ATTR, "isDefined", BOOL),
                            I32Eqz,
                            If(E),
                            I32Const(0),
                            Return,
                            End,
                        ]);
                    }
                    if !enumeration {
                        c.extend([
                            LocalGet(source),
                            LocalGet(name),
                            call!(ATTR, "getAttribute", GET),
                            LocalSet(val),
                        ]);
                    }
                    if text {
                        let append = call!(
                            BUILD,
                            "append",
                            "(Ljava/lang/Object;)Ljava/lang/StringBuilder;"
                        );
                        c.extend([
                            LocalGet(buffer),
                            LocalGet(name),
                            append.clone(),
                            lit!("="),
                            append.clone(),
                            LocalGet(val),
                        ]);
                        let attr = l.classes.load(ATTR)?;
                        l.type_test(attr, &mut c);
                        c.extend([
                            If(BlockType::Result(PAYLOAD)),
                            lit!("**AttributeSet**"),
                            Else,
                            LocalGet(val),
                            End,
                            append.clone(),
                            lit!(" "),
                            append,
                            Drop,
                        ]);
                    } else if equal {
                        c.extend([
                            LocalGet(val),
                            LocalGet(1),
                            LocalGet(name),
                            call!(ATTR, "getAttribute", GET),
                            stat!("java/util/Objects", "equals", CONTAINS),
                            I32Eqz,
                            If(E),
                            I32Const(0),
                            Return,
                            End,
                        ]);
                    } else if key == "addAttributes" {
                        c.extend([
                            LocalGet(0),
                            LocalGet(name),
                            LocalGet(val),
                            call!(SIMPLE, "addAttribute", ADD),
                        ]);
                    } else {
                        if !enumeration {
                            c.extend([
                                LocalGet(0),
                                LocalGet(name),
                                LocalGet(val),
                                call!(SIMPLE, "containsAttribute", CONTAINS),
                            ]);
                        }
                        if key == "containsAttributes" {
                            c.extend([I32Eqz, If(E), I32Const(0), Return, End]);
                        } else {
                            if !enumeration {
                                c.push(If(E));
                            }
                            c.extend([
                                LocalGet(0),
                                LocalGet(name),
                                call!(SIMPLE, "removeAttribute", "(Ljava/lang/Object;)V"),
                            ]);
                            if !enumeration {
                                c.push(End);
                            }
                        }
                    }
                    c.extend([Br(0), End, End]);
                    if equal || key == "containsAttributes" {
                        c.push(I32Const(1));
                    }
                    if text {
                        c.extend([
                            LocalGet(buffer),
                            call!(BUILD, "toString", "()Ljava/lang/String;"),
                        ]);
                    }
                }
                _ => bail!("unknown attribute method {m:?}"),
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
