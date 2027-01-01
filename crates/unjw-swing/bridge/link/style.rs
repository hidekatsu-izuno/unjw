//! Marshal component metrics to the Rust LayoutStyle implementation.
use super::*;
use unjw_swing::api::{
    component::{ABSTRACT_BUTTON, CHECK, COMPONENT, GET_MODEL, LABEL, RADIO, SWITCH},
    laf::{GET_LAF, MANAGER, METAL},
    style::*,
};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    if m.class == DEFAULT && !matches!(key, "<init>" | "getPreferredGap" | "getContainerGap") {
        return super::lookup::style::bind(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    macro_rules! call {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($ty, $name, $desc), $ty == "javax/swing/Icon")?
                    .0,
            )
        };
    }
    macro_rules! global {
        ($k:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: m.class.clone(),
                    name: $k.into(),
                    descriptor: STYLE_TYPE.into(),
                },
                true,
                true,
            )?
            .index
        };
    }
    match key {
        "<init>" => nonnull(0, l, &mut c),
        "setInstance" => c.extend([LocalGet(0), GlobalSet(global!("override"))]),
        "getInstance" => {
            let g = global!("override");
            c.extend([
                GlobalGet(g),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                Call(l.call(class, &method(MANAGER, "getLookAndFeel", GET_LAF), false)?),
                call!("javax/swing/LookAndFeel", "getLayoutStyle", GET),
                Else,
                GlobalGet(g),
                End,
            ]);
        }
        "getLayoutStyle" if m.class != METAL => {
            nonnull(0, l, &mut c);
            let ty = l.classes.load(DEFAULT)?;
            c.extend([
                Call(l.initialize(ty)),
                Call(l.call(class, &method(DEFAULT, "getInstance", GET), false)?),
            ]);
        }
        "getLayoutStyle" => {
            nonnull(0, l, &mut c);
            let metal = m.class == METAL;
            let g = global!("layoutStyle");
            let id = l.allocate(class, if metal { METAL_STYLE } else { DEFAULT })?;
            c.extend([
                GlobalGet(g),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                GlobalSet(g),
                End,
                GlobalGet(g),
            ]);
        }
        _ => {
            let pair = key == "getPreferredGap";
            let next = if pair { 6 } else { 4 };
            let temp = next + 1;
            let group = next + 2;
            let result = next + 4;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            for i in 0..if pair { 4 } else { 2 } {
                nonnull(i, l, &mut c);
            }
            let position = if pair { 4 } else { 2 };
            c.extend([
                LocalGet(position),
                I32Const(1),
                I32And,
                I32Eqz,
                LocalGet(position),
                I32Const(7),
                I32GtU,
                I32Or,
                If(EMPTY),
            ]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
            if m.class == DEFAULT && pair {
                c.extend([
                    LocalGet(3),
                    call!("java/lang/Enum", "ordinal", "()I"),
                    I32Const(2),
                    I32Eq,
                    LocalGet(position),
                    I32Const(3),
                    I32Eq,
                    LocalGet(position),
                    I32Const(7),
                    I32Eq,
                    I32Or,
                    I32And,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(position),
                    call!(DEFAULT, "getIndent", unjw_swing::api::lookup::GAP),
                    LocalTee(result),
                    I32Const(0),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(result),
                    Return,
                    End,
                    I32Const(6),
                    Return,
                    End,
                ]);
            }
            let ints = l.classes.load("[I")?;
            c.extend([I32Const(20), l.new_array(ints), LocalSet(next)]);
            for source in 1..=if pair { 2 } else { 1 } {
                let base = 10 * (source - 1) as i32;
                macro_rules! index {
                    ($i:expr) => {
                        c.extend([LocalGet(next), cast(ints), I32Const(base + $i)])
                    };
                }
                for (id, name) in [(1, LABEL), (2, SWITCH), (3, CHECK), (4, RADIO)] {
                    c.extend([
                        LocalGet(source),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(name)?)),
                        If(EMPTY),
                    ]);
                    index!(0);
                    c.extend([I32Const(id), ArraySet(ints), End]);
                }
                c.extend([
                    LocalGet(next),
                    cast(ints),
                    I32Const(base),
                    ArrayGet(ints),
                    I32Const(2),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(source),
                    call!(ABSTRACT_BUTTON, "getModel", GET_MODEL),
                    LocalTee(temp),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(BUTTON)?)),
                    If(EMPTY),
                    LocalGet(temp),
                    call!(BUTTON, "getGroup", "()Ljavax/swing/ButtonGroup;"),
                    LocalSet(group + source - 1),
                    End,
                    End,
                    LocalGet(next),
                    cast(ints),
                    I32Const(base),
                    ArrayGet(ints),
                    I32Const(3),
                    I32GeS,
                    If(EMPTY),
                    LocalGet(source),
                    call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(temp),
                ]);
                for (i, name) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
                    index!(1 + i as i32);
                    let inset = "java/awt/Insets";
                    field(
                        l.classes.load(inset)?,
                        slot(l, class, m, inset, name, "I")?,
                        temp,
                        &mut c,
                    );
                    c.push(ArraySet(ints));
                }
                index!(5);
                c.extend([
                    LocalGet(source),
                    call!(ABSTRACT_BUTTON, "isBorderPainted", "()Z"),
                    I32Eqz,
                    LocalGet(source),
                    call!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                ]);
                let resource = l.classes.load("javax/swing/plaf/UIResource")?;
                l.type_test(resource, &mut c);
                c.extend([I32And, ArraySet(ints)]);
                if source == 1 && pair {
                    c.extend([
                        LocalGet(3),
                        call!("java/lang/Enum", "ordinal", "()I"),
                        I32Const(2),
                        I32Eq,
                        If(EMPTY),
                    ]);
                    index!(6);
                    c.extend([
                        LocalGet(source),
                        call!(ABSTRACT_BUTTON, "getIcon", "()Ljavax/swing/Icon;"),
                        LocalTee(temp),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        I32Const(13),
                        Else,
                        LocalGet(temp),
                        call!("javax/swing/Icon", "getIconWidth", "()I"),
                        End,
                        ArraySet(ints),
                    ]);
                    for (i, k) in [(7, "getIconTextGap"), (8, "getHorizontalAlignment")] {
                        index!(i);
                        c.extend([
                            LocalGet(source),
                            call!(ABSTRACT_BUTTON, k, "()I"),
                            ArraySet(ints),
                        ]);
                    }
                    index!(9);
                    c.extend([
                        LocalGet(source),
                        call!(
                            "java/awt/Component",
                            "getComponentOrientation",
                            "()Ljava/awt/ComponentOrientation;"
                        ),
                        call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                        I32Eqz,
                        ArraySet(ints),
                        End,
                    ]);
                }
                c.push(End);
            }
            c.extend([
                LocalGet(next),
                cast(ints),
                I32Const(i32::from(m.class == METAL_STYLE)),
            ]);
            if pair {
                c.extend([LocalGet(3), call!("java/lang/Enum", "ordinal", "()I")]);
            } else {
                c.push(I32Const(-1));
            }
            c.extend([
                LocalGet(position),
                LocalGet(group),
                RefIsNull,
                I32Eqz,
                LocalGet(group),
                LocalGet(group + 1),
                RefEq,
                I32And,
                Call(l.import(Import::SwingComponentGap)),
                LocalSet(result),
                LocalGet(result),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
