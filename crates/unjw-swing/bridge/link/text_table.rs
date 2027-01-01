#![allow(unused_macros)]
//! Bridge TableView extensions to the native column planner.
use super::*;
use unjw_swing::api::{
    highlighter::{VIEW, view as v},
    html as h,
    size::{SIZE, SIZE_ARRAY},
    text::ELEMENT,
    text_table as t, text_views as tv,
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const RECT: &str = "java/awt/Rectangle";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$n:ident,$c:ident) => {
        macro_rules! vf {
            ($t:expr,$key:expr,$sig:expr) => {
                $l.virtual_call(
                    $class,
                    &method($t, $key, $sig),
                    matches!($t, ELEMENT | "java/awt/Shape"),
                )?
                .0
            };
        }
        macro_rules! call {
            ($t:expr,$key:expr,$sig:expr) => {
                Call(vf!($t, $key, $sig))
            };
        }
        macro_rules! direct {
            ($t:expr,$key:expr,$sig:expr) => {
                Call($l.special_call($class, &method($t, $key, $sig), false)?.0)
            };
        }
        macro_rules! get {
            ($key:expr,$sig:expr) => {
                field(
                    $class,
                    read_slot($l, $class, $m, $n, $key, $sig)?,
                    0,
                    &mut $c,
                )
            };
        }
        macro_rules! put {
            ($key:expr,$sig:expr,$val:expr) => {
                $c.extend([
                    LocalGet(0),
                    cast($class),
                    $val,
                    store($class, slot($l, $class, $m, $n, $key, $sig)?),
                ])
            };
        }
        macro_rules! owner {
            () => {{
                if $n == t::classes($n).table {
                    $c.push(LocalGet(0));
                } else {
                    get!("this$0", t::classes($n).outer);
                }
            }};
        }
        macro_rules! parent_field {
            ($key:expr,$sig:expr) => {{
                owner!();
                let ty = $l.classes.load(t::classes($n).table)?;
                $c.extend([
                    cast(ty),
                    StructGet {
                        struct_type_index: ty,
                        field_index: read_slot($l, $class, $m, t::classes($n).table, $key, $sig)?,
                    },
                ]);
            }};
        }
        macro_rules! new_size {
            ($id:expr) => {{
                let ty = $l.allocate($class, SIZE)?;
                let init = $l
                    .construct($class, &method(SIZE, "<init>", "()V"), ty, ty)?
                    .context("table size requirements")?;
                $c.extend([$l.new_object(ty), LocalTee($id), Call(init)]);
            }};
        }
    };
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if k != "occupied" {
        nonnull(0, l, &mut c);
    }
    match k {
        "<init>" => {
            let parent = l.classes.load(tv::BOX_VIEW)?;
            let init = l
                .construct(
                    class,
                    &method(tv::BOX_VIEW, k, tv::AXIS_INIT),
                    parent,
                    class,
                )?
                .context("table box")?;
            c.extend([
                LocalGet(0),
                LocalGet(if n == t::classes(n).table { 1 } else { 2 }),
                I32Const(i32::from(n != t::classes(n).row)),
                Call(init),
            ]);
            if n == t::classes(n).table {
                locals.push(PAYLOAD);
                new_size!(2);
                put!("totalColumnRequirements", t::REQUEST, LocalGet(2));
            } else {
                put!("this$0", t::classes(n).outer, LocalGet(1));
            }
        }
        "createTableRow" | "createTableCell" => {
            locals.push(PAYLOAD);
            let name = if k == "createTableRow" {
                t::classes(n).row
            } else {
                t::CELL
            };
            let ty = l.allocate(class, name)?;
            let init = l
                .construct(class, &method(name, "<init>", t::classes(n).init), ty, ty)?
                .context("table child")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(2),
            ]);
        }
        "getGridRow" => get!("row", "I"),
        "getGridColumn" => get!("col", "I"),
        "setGridLocation" => {
            put!("row", "I", LocalGet(1));
            put!("col", "I", LocalGet(2));
        }
        "getColumnCount" | "getRowCount" | "getResizeWeight" => c.push(I32Const(1)),
        "replace" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(tv::BOX_VIEW, k, d),
            ]);
            let table = l.classes.load(t::classes(n).table)?;
            owner!();
            c.extend([
                cast(table),
                RefNull(NULL_REF),
                store(
                    table,
                    slot(
                        l,
                        class,
                        m,
                        t::classes(n).table,
                        "columnRequirements",
                        SIZE_ARRAY,
                    )?,
                ),
            ]);
        }
        "forwardUpdate" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                direct!(tv::BOX_VIEW, k, d),
                LocalGet(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(5),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(5),
                LocalGet(3),
                call!("java/awt/Shape", "getBounds", "()Ljava/awt/Rectangle;"),
                LocalSet(5),
            ]);
            let r = l.classes.load(RECT)?;
            for key in ["x", "y", "width", "height"] {
                field(r, read_slot(l, class, m, RECT, key, "I")?, 5, &mut c);
            }
            c.push(call!("java/awt/Component", "repaint", "(IIII)V"));
        }
        "getViewAtPosition" => {
            locals.extend([I, PAYLOAD, PAYLOAD]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(3),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(4),
                call!(VIEW, "getStartOffset", "()I"),
                LocalGet(1),
                I32LeS,
                LocalGet(4),
                call!(VIEW, "getEndOffset", "()I"),
                LocalGet(1),
                I32GtS,
                I32And,
                If(E),
                LocalGet(4),
                LocalSet(5),
                Br(2),
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(5),
                RefIsNull,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32Eq,
                I32And,
                If(E),
                LocalGet(4),
                LocalSet(5),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalSet(3),
                End,
                LocalGet(5),
                RefIsNull,
                LocalGet(2),
                RefIsNull,
                I32Or,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(0),
                LocalGet(3),
                LocalGet(2),
                call!(VIEW, "getChildAllocation", v::ALLOC),
                call!(RECT, "setBounds", "(Ljava/awt/Rectangle;)V"),
                End,
                LocalGet(5),
            ]);
        }
        "getPreferredSpan" | "getMinimumSpan" | "getMaximumSpan" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                If(E),
                LocalGet(0),
                LocalGet(1),
                direct!(tv::BOX_VIEW, k, d),
                Return,
                End,
            ]);
            if n == t::classes(n).row && k == "getMaximumSpan" {
                c.push(F32Const((i32::MAX as f32).into()));
            } else {
                if n == t::classes(n).table {
                    c.extend([
                        LocalGet(0),
                        I32Const(0),
                        RefNull(NULL_REF),
                        call!(n, "calculateMinorAxisRequirements", t::REQUIREMENTS),
                    ]);
                } else {
                    parent_field!("totalColumnRequirements", t::REQUEST);
                }
                c.push(LocalSet(2));
                let prop = match k {
                    "getPreferredSpan" => "preferred",
                    "getMinimumSpan" => "minimum",
                    _ => "maximum",
                };
                field(
                    l.classes.load(SIZE)?,
                    read_slot(l, class, m, SIZE, prop, "I")?,
                    2,
                    &mut c,
                );
                c.push(F32ConvertI32S);
            }
        }
        "rowAt" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(t::classes(n).row)?)),
                If(E),
                LocalGet(2),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "occupied" => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getAttributes", tv::ATTR),
            ]);
            let ty = l.classes.load(h::ATTRIBUTE)?;
            c.push(Call(l.initialize(ty)));
            for key in ["ROWSPAN", "COLSPAN"] {
                let id = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: h::ATTRIBUTE.into(),
                            name: key.into(),
                            descriptor: h::ATTRIBUTE_TYPE.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.push(GlobalGet(id));
            }
            c.extend([
                LocalGet(1),
                TypedSelect(PAYLOAD),
                I32Const(1),
                Call(l.call(
                    class,
                    &method(h::HTML, "getIntegerAttributeValue", h::INTEGER),
                    false,
                )?),
            ]);
        }
        _ => return layout::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
mod layout;
