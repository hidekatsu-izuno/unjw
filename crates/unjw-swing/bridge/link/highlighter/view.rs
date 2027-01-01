//! Leaf defaults and overridable traversal methods from javax.swing.text.View.
mod updates;
use super::*;
use unjw_swing::api::{caret, highlighter::view as spec, jlist::BIAS};
const I: ValType = ValType::I32;
const POS_BIAS: &str = "Ljavax/swing/text/Position$Bias;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if k.contains("Update") || matches!(k, "updateAfterChange" | "updateLayout" | "updateChildren")
    {
        return updates::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    if k != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$key:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $key, $d),
                matches!($t, DOC | SHAPE | ELEMENT | caret::API),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(vf!($t, $key, $d))
        };
    }
    macro_rules! view {
        ($key:expr,$d:expr) => {
            call!(VIEW, $key, $d)
        };
    }
    macro_rules! constant {
        ($owner:expr,$key:expr,$d:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: $owner.into(),
                    name: $key.into(),
                    descriptor: $d.into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    macro_rules! forward {
        () => {{
            let ty = l.classes.load(BIAS)?;
            c.extend([
                Call(l.initialize(ty)),
                GlobalGet(constant!(BIAS, "Forward", POS_BIAS)),
            ]);
        }};
    }
    macro_rules! count {
        () => {
            c.extend([LocalGet(0), view!("getViewCount", "()I")])
        };
    }
    macro_rules! parent {
        () => {
            c.extend([LocalGet(0), view!("getParent", spec::PARENT)])
        };
    }
    macro_rules! inside {
        ($id:expr) => {
            c.extend([
                LocalGet($id),
                call!(SHAPE, "getBounds", "()Ljava/awt/Rectangle;"),
                LocalGet(1),
                F64PromoteF32,
                LocalGet(2),
                F64PromoteF32,
                call!(RECT, "contains", "(DD)Z"),
            ])
        };
    }
    macro_rules! length {
        () => {
            c.extend([
                LocalGet(0),
                view!("getDocument", GET_DOC),
                call!(DOC, "getLength", "()I"),
            ])
        };
    }
    match k {
        "<clinit>" => {
            let ty = l.classes.load(spec::BIASES)?;
            c.extend([
                I32Const(1),
                l.new_array(ty),
                GlobalSet(constant!(VIEW, "sharedBiasReturn", spec::BIASES)),
            ]);
        }
        "getParent" => field(
            class,
            read_slot(l, class, m, VIEW, "parent", spec::VIEW_TYPE)?,
            0,
            &mut c,
        ),
        "setParent" => {
            locals.push(I);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
            ]);
            count!();
            c.extend([
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                view!("getView", spec::CHILD),
                view!("getParent", spec::PARENT),
                LocalGet(0),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                view!("getView", spec::CHILD),
                RefNull(NULL_REF),
                view!(k, d),
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                End,
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, VIEW, "parent", spec::VIEW_TYPE)?),
            ]);
        }
        "getContainer" | "getViewFactory" | "preferenceChanged" => {
            let notify = k == "preferenceChanged";
            let id = if notify { 4 } else { 1 };
            locals.push(PAYLOAD);
            parent!();
            c.extend([LocalTee(id), RefIsNull, I32Eqz, If(EMPTY), LocalGet(id)]);
            if notify {
                c.extend([LocalGet(0), LocalGet(2), LocalGet(3)]);
            }
            c.extend([view!(k, d), Return, End]);
            if !notify {
                c.push(RefNull(NULL_REF));
            }
        }
        "getGraphics" => c.extend([
            LocalGet(0),
            view!("getContainer", spec::HOST),
            call!(AWT, k, d),
        ]),
        "getAttributes" => {
            field(
                class,
                read_slot(l, class, m, VIEW, "elem", "Ljavax/swing/text/Element;")?,
                0,
                &mut c,
            );
            c.push(call!(ELEMENT, k, d));
        }
        "isVisible" => c.push(I32Const(1)),
        "getMinimumSpan" | "getMaximumSpan" => c.extend([
            LocalGet(0),
            LocalGet(1),
            view!("getResizeWeight", "(I)I"),
            I32Eqz,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            view!("getPreferredSpan", spec::AXIS),
            Return,
            End,
            F32Const(
                if k == "getMinimumSpan" {
                    0f32
                } else {
                    i32::MAX as f32
                }
                .into(),
            ),
        ]),
        "getAlignment" => c.push(F32Const(0.5f32.into())),
        "getBreakWeight" => c.extend([
            I32Const(1000),
            I32Const(0),
            LocalGet(3),
            LocalGet(0),
            LocalGet(1),
            view!("getPreferredSpan", spec::AXIS),
            F32Gt,
            Select,
        ]),
        "getViewCount" | "getResizeWeight" => c.push(I32Const(0)),
        "getView" | "getChildAllocation" => c.push(RefNull(NULL_REF)),
        "breakView" | "createFragment" => c.push(LocalGet(0)),
        "setSize" | "replace" => {}
        "removeAll" | "remove" => {
            c.push(LocalGet(0));
            if k == "removeAll" {
                c.push(I32Const(0));
                count!();
            } else {
                c.extend([LocalGet(1), I32Const(1)]);
            }
            c.extend([RefNull(NULL_REF), view!("replace", spec::REPLACE)]);
        }
        "append" | "insert" => {
            let ty = l.classes.load(spec::VIEWS)?;
            let child = if k == "insert" { 2 } else { 1 };
            locals.push(PAYLOAD);
            c.extend([
                I32Const(1),
                l.new_array(ty),
                LocalTee(child + 1),
                cast(ty),
                I32Const(0),
                LocalGet(child),
                ArraySet(ty),
                LocalGet(0),
            ]);
            if k == "insert" {
                c.push(LocalGet(1));
            } else {
                count!();
            }
            c.extend([
                I32Const(0),
                LocalGet(child + 1),
                view!("replace", spec::REPLACE),
            ]);
        }
        "getViewIndex" if d == spec::INDEX => c.push(I32Const(-1)),
        "getViewIndex" => {
            locals.extend([I, PAYLOAD]);
            count!();
            c.extend([
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                LocalTee(4),
                LocalGet(3),
                view!("getChildAllocation", spec::ALLOC),
                LocalTee(5),
                RefIsNull,
                BrIf(0),
            ]);
            inside!(5);
            c.extend([
                If(EMPTY),
                LocalGet(4),
                Return,
                End,
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        "getToolTipText" => {
            locals.push(I);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                view!("getViewIndex", spec::AT),
                LocalTee(4),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(4),
                LocalGet(3),
                view!("getChildAllocation", spec::ALLOC),
                LocalSet(3),
            ]);
            inside!(3);
            c.extend([
                If(EMPTY),
                LocalGet(0),
                LocalGet(4),
                view!("getView", spec::CHILD),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                view!(k, d),
                Return,
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "modelToView" => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            forward!();
            c.push(view!(k, ONE_VIEW));
        }
        "viewToModel" => {
            let arr = l.classes.load(spec::BIASES)?;
            let field = constant!(VIEW, "sharedBiasReturn", spec::BIASES);
            c.extend([GlobalGet(field), cast(arr), I32Const(0)]);
            forward!();
            c.extend([
                ArraySet(arr),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                GlobalGet(field),
                view!(k, spec::TO_MODEL),
            ]);
        }
        "getNextVisualPositionFrom" => {
            locals.extend([PAYLOAD, PAYLOAD, I, I]);
            let bad = l.allocate(class, BAD)?;
            let ctor = l
                .construct(
                    class,
                    &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
                    bad,
                    bad,
                )?
                .context("bad position")?;
            c.extend([
                LocalGet(1),
                I32Const(-1),
                I32LtS,
                If(BlockType::Result(I)),
                I32Const(1),
                Else,
                LocalGet(1),
            ]);
            length!();
            c.extend([
                I32GtS,
                End,
                If(EMPTY),
                l.new_object(bad),
                LocalTee(6),
                Call(
                    l.string_literal(&"Invalid position".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(1),
                Call(ctor),
                LocalGet(6),
                Throw(exceptions::TAG),
                End,
            ]);
            nonnull(5, l, &mut c);
            let biases = l.classes.load(spec::BIASES)?;
            c.extend([LocalGet(5), cast(biases), ArrayLen, I32Eqz, If(EMPTY)]);
            throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
            c.push(End);
            c.extend([LocalGet(5), cast(biases), I32Const(0)]);
            forward!();
            c.push(ArraySet(biases));
            for direction in [7, 3, 1, 5] {
                let back = direction == 7 || direction == 1;
                c.extend([
                    LocalGet(4),
                    I32Const(direction),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(1),
                    I32Const(-1),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                ]);
                if back {
                    c.extend([
                        view!("getEndOffset", "()I"),
                        I32Const(1),
                        I32Sub,
                        I32Const(0),
                        Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                    ]);
                } else {
                    c.push(view!("getStartOffset", "()I"));
                }
                c.extend([Return, End]);
                if direction == 7 {
                    c.extend([
                        LocalGet(1),
                        I32Const(1),
                        I32Sub,
                        I32Const(0),
                        Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                        Return,
                    ]);
                } else if direction == 3 {
                    c.extend([LocalGet(1), I32Const(1), I32Add]);
                    length!();
                    c.extend([
                        Call(l.call(class, &method("java/lang/Math", "min", "(II)I"), false)?),
                        Return,
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        view!("getContainer", spec::HOST),
                        LocalTee(6),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(TEXT_COMPONENT)?)),
                        I32Eqz,
                        If(EMPTY),
                        I32Const(-1),
                        Return,
                        End,
                        LocalGet(6),
                        call!(TEXT_COMPONENT, "getCaret", caret::GET),
                        LocalTee(7),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(7),
                        call!(caret::API, "getMagicCaretPosition", "()Ljava/awt/Point;"),
                        LocalTee(7),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        I32Const(1),
                        LocalSet(8),
                    ]);
                    let point = "java/awt/Point";
                    field(
                        l.classes.load(point)?,
                        read_slot(l, class, m, point, "x", "I")?,
                        7,
                        &mut c,
                    );
                    c.extend([
                        LocalSet(9),
                        End,
                        End,
                        LocalGet(6),
                        LocalGet(1),
                        LocalGet(6),
                        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                        call!(DOC, "getLength", "()I"),
                        I32Const(i32::from(back)),
                        LocalGet(8),
                        LocalGet(9),
                        RefFunc(vf!(
                            TEXT_COMPONENT,
                            "modelToView",
                            "(I)Ljava/awt/Rectangle;"
                        )),
                        RefFunc(vf!(RECT, "getX", "()D")),
                        RefFunc(vf!(RECT, "getY", "()D")),
                        Call(l.import(Import::SwingTextViewVertical)),
                        Return,
                    ]);
                }
                c.push(End);
            }
            c.extend([
                Call(
                    l.string_literal(&"Bad direction: ".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(4),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "toString", "(I)Ljava/lang/String;"),
                    false,
                )?),
                call!(
                    "java/lang/String",
                    "concat",
                    "(Ljava/lang/String;)Ljava/lang/String;"
                ),
                LocalSet(6),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                LocalGet(6),
                &mut c,
            );
        }
        _ => bail!("unknown View method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
