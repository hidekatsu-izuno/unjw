//! A table is the factory for TR, TD, TH and CAPTION. Nested text is
//! resolved by the surrounding editor factory.
use super::*;
use hv::table as ht;
use unjw_swing::api::text_table as t;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if k != "occupied" {
        nonnull(0, l, &mut c);
    }
    ops!(l, class, m, n, c);
    macro_rules! name {
        () => {{
            c.extend([LocalGet(1), call!(ELEMENT, "getAttributes", tv::ATTR)]);
            key!(a::STYLE, "NameAttribute", a::VALUE);
            c.push(call!(a::ATTR, "getAttribute", a::GET));
        }};
    }
    macro_rules! tag {
        ($field:expr) => {{
            c.push(LocalGet(2));
            key!(h::TAG, $field, h::TAG_TYPE);
            c.push(RefEq);
        }};
    }
    macro_rules! ensure {
        () => {{
            get!("columnRequirements", "[Ljavax/swing/SizeRequirements;");
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                I32Const(0),
                RefNull(NULL_REF),
                call!(n, "calculateMinorAxisRequirements", t::REQUIREMENTS),
                Drop,
                End,
            ]);
        }};
    }
    match (n, k) {
        (ht::CELL, "<init>") => {
            let base = l.classes.load(hv::BLOCK)?;
            let init = l
                .construct(class, &method(hv::BLOCK, k, tv::AXIS_INIT), base, class)?
                .context("HTML cell")?;
            c.extend([LocalGet(0), LocalGet(1), I32Const(1), Call(init)]);
        }
        (_, "getStyleSheet") => c.extend([
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            call!(kit::DOC, k, kit::GET_SS),
        ]),
        (_, "getViewFactory") => c.push(LocalGet(0)),
        (_, "createTableRow") => {
            locals.push(PAYLOAD);
            name!();
            c.push(LocalSet(2));
            tag!("TR");
            c.extend([I32Eqz, If(E), RefNull(NULL_REF), Return, End]);
            let ty = l.allocate(class, ht::ROW)?;
            let init = l
                .construct(class, &method(ht::ROW, "<init>", ht::INIT), ty, ty)?
                .context("HTML row")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(2),
            ]);
        }
        (_, "create") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            name!();
            c.push(LocalSet(2));
            tag!("TR");
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(n, "createTableRow", ht::NEW_ROW),
                Return,
                End,
            ]);
            for (key, view) in [("TD", ht::CELL), ("CAPTION", hv::PARA)] {
                tag!(key);
                if view == ht::CELL {
                    tag!("TH");
                    c.push(I32Or);
                }
                let ty = l.allocate(class, view)?;
                let init = l
                    .construct(class, &method(view, "<init>", tv::INIT_VIEW), ty, ty)?
                    .context("HTML cell factory")?;
                c.extend([
                    If(E),
                    l.new_object(ty),
                    LocalTee(3),
                    LocalGet(1),
                    Call(init),
                    LocalGet(3),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                call!(VIEW, "getParent", v::PARENT),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                call!(VIEW, "getViewFactory", ht::GET_FACTORY),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                Call(
                    l.virtual_call(class, &method(v::FACTORY, "create", tv::CREATE), true)?
                        .0,
                ),
            ]);
        }
        (_, "insertUpdate" | "removeUpdate") => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(0),
            direct!(tv::BOX_VIEW, k, v::UPDATE),
        ]),
        (_, "invalidateGrid") => put!(
            "columnRequirements",
            "[Ljavax/swing/SizeRequirements;",
            RefNull(NULL_REF)
        ),
        (_, "getColumnsOccupied" | "getRowsOccupied") => c.extend([
            LocalGet(1),
            I32Const(i32::from(k == "getRowsOccupied")),
            stat!(n, "occupied", t::SPAN),
        ]),
        (_, "getColumnCount") => {
            ensure!();
            get!("columnSpans", "[I");
            c.extend([cast(l.classes.load("[I")?), ArrayLen]);
        }
        (_, "getColumnSpan") => {
            ensure!();
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(n, "getColumnCount", "()I"),
                I32GeU,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            let ty = l.classes.load("[I")?;
            get!("columnSpans", "[I");
            c.extend([cast(ty), LocalGet(1), ArrayGet(ty)]);
        }
        (_, "getRowCount" | "getRowSpan") => {
            if k == "getRowCount" {
                locals.push(I);
            }
            locals.extend([I, I, PAYLOAD]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(n, "rowAt", v::CHILD),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            if k == "getRowSpan" {
                c.extend([
                    LocalGet(3),
                    LocalGet(1),
                    I32Eq,
                    If(E),
                    LocalGet(4),
                    I32Const(1),
                    call!(VIEW, "getPreferredSpan", v::AXIS),
                    I32TruncSatF32S,
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                if k == "getRowCount" {
                    LocalGet(3)
                } else {
                    I32Const(0)
                },
            ]);
        }
        (_, "getMultiRowSpan") => {
            locals.push(I);
            c.extend([
                LocalGet(2),
                LocalGet(0),
                call!(n, "getRowCount", "()I"),
                I32GeU,
                If(E),
                I32Const(0),
                Return,
                End,
                Block(E),
                Loop(E),
                LocalGet(1),
                LocalGet(2),
                I32GtS,
                BrIf(1),
                LocalGet(3),
                LocalGet(0),
                LocalGet(1),
                call!(n, "getRowSpan", "(I)I"),
                I32Add,
                LocalSet(3),
                LocalGet(1),
                I32Const(1),
                I32Add,
                LocalSet(1),
                Br(0),
                End,
                End,
                LocalGet(3),
            ]);
        }
        (_, "cellSpacing" | "borderSize") => {
            let spacing = k == "cellSpacing";
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getAttributes", tv::ATTR),
            ]);
            key!(
                h::ATTRIBUTE,
                if spacing { "CELLSPACING" } else { "BORDER" },
                h::ATTRIBUTE_TYPE
            );
            c.extend([
                I32Const(if spacing { 2 } else { 0 }),
                stat!(h::HTML, "getIntegerAttributeValue", h::INTEGER),
            ]);
        }
        (_, "layoutColumns") => {
            locals.extend([I, I, I]);
            let ints = l.classes.load("[I")?;
            c.extend([
                LocalGet(0),
                call!(n, "cellSpacing", "()I"),
                LocalSet(5),
                LocalGet(0),
                call!(n, "borderSize", "()I"),
                LocalSet(6),
                LocalGet(1),
                LocalGet(5),
                LocalGet(3),
                cast(ints),
                ArrayLen,
                I32Const(1),
                I32Add,
                I32Mul,
                I32Sub,
                LocalGet(6),
                I32Const(2),
                I32Mul,
                I32Sub,
                RefNull(NULL_REF),
                LocalGet(4),
                LocalGet(2),
                LocalGet(3),
                stat!(
                    "javax/swing/SizeRequirements",
                    "calculateTiledPositions",
                    "(ILjavax/swing/SizeRequirements;[Ljavax/swing/SizeRequirements;[I[I)V"
                ),
                Block(E),
                Loop(E),
                LocalGet(7),
                LocalGet(2),
                cast(ints),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(2),
                cast(ints),
                LocalGet(7),
                LocalGet(2),
                cast(ints),
                LocalGet(7),
                ArrayGet(ints),
                LocalGet(6),
                I32Add,
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalGet(5),
                I32Mul,
                I32Add,
                ArraySet(ints),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
            ]);
        }
        _ => return super::super::text_table::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
