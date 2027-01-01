//! Guest object identity and AWT callbacks for GroupLayout.
use super::*;
use unjw_swing::api::{
    group_layout::{ALIGN, BASE, FLAGS, GROUP, JC, LAYOUT, OBJECTS, PAR, SEQ},
    style,
};
use unjw_swing::group_layout::edit::{ArgumentError, Edit};
const EMPTY: BlockType = BlockType::Empty;
const CONTAINER: &str = "java/awt/Container";
const AWT: &str = "java/awt/Component";
const DIM: &str = "java/awt/Dimension";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let args = l.signature(d)?.params.len() as u32;
    let layout = m.class == LAYOUT;
    let receiver = if layout { LAYOUT } else { GROUP };
    let state = args + 1 + u32::from(key == "toString");
    let data = state + 1;
    let obj = state + 2;
    let tmp = state + 3;
    let result = state + 4;
    let mut locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32];
    if key == "toString" {
        locals.insert(0, PAYLOAD);
    }
    let mut c = vec![];
    let arrays = l.classes.load(OBJECTS)?;
    let ints = l.classes.load("[I")?;
    let base = l.classes.load(receiver)?;
    let index = slot(l, class, m, receiver, "state", OBJECTS)?;
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($ty:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($ty, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(vf!($ty, $k, $d))
        };
    }
    macro_rules! guard {
        ($msg:expr) => {{
            c.push(If(EMPTY));
            let text = Call(l.string_literal(&$msg.encode_utf16().collect::<Vec<_>>()).1);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                text,
                &mut c,
            );
            c.push(End);
        }};
    }
    macro_rules! check {
        ($n:expr,$msg:expr) => {{
            c.extend([LocalGet($n), RefIsNull]);
            guard!($msg);
        }};
    }
    macro_rules! get {
        ($n:expr) => {
            c.extend([
                LocalGet(state),
                cast(arrays),
                I32Const($n),
                ArrayGet(arrays),
            ])
        };
    }
    macro_rules! put {
        ($a:expr,$n:expr,$v:expr) => {
            c.extend([
                LocalGet($a),
                cast(arrays),
                I32Const($n),
                $v,
                ArraySet(arrays),
            ])
        };
    }
    macro_rules! num {
        ($n:expr,$v:expr) => {
            c.extend([LocalGet(data), cast(ints), I32Const($n), $v, ArraySet(ints)])
        };
    }
    macro_rules! ordinal {
        ($n:expr,$v:expr) => {
            c.extend([
                LocalGet(data),
                cast(ints),
                I32Const($n),
                LocalGet($v),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(-1),
                Else,
                LocalGet($v),
                call!("java/lang/Enum", "ordinal", "()I"),
                End,
                ArraySet(ints),
            ])
        };
    }
    macro_rules! group_state {
        ($v:expr) => {{
            let id = l.classes.load(GROUP)?;
            field(id, slot(l, class, m, GROUP, "state", OBJECTS)?, $v, &mut c);
        }};
    }
    if key == "<init>" {
        check!(1, "Container must be non-null");
        c.extend([
            LocalGet(0),
            cast(base),
            I32Const(9),
            l.new_array(arrays),
            LocalTee(state),
            store(base, index),
            I32Const(4),
            l.new_array(ints),
            LocalSet(data),
        ]);
        num!(0, I32Const(1));
        put!(state, 0, LocalGet(1));
        put!(state, 6, LocalGet(data));
    } else {
        field(base, index, 0, &mut c);
        c.push(LocalSet(state));
        if layout
            && (key.starts_with("set")
                || matches!(
                    key,
                    "replace" | "removeLayoutComponent" | "invalidateLayout"
                ))
        {
            get!(6);
            c.extend([cast(ints), I32Const(3), I32Const(0), ArraySet(ints)]);
        }
        if !layout
            || matches!(key, "replace" | "linkSize" | "removeLayoutComponent")
            || (key == "setHonorsVisibility" && args == 2)
        {
            let mut first = RefNull(NULL_REF);
            let mut second = RefNull(NULL_REF);
            let mut placement = RefNull(NULL_REF);
            let mut align = None;
            let mut sizes = None;
            let mut preferred = None;
            let baseline = d.starts_with("(Z");
            let start = if baseline { 2 } else { 1 };
            c.extend([I32Const(7), l.new_array(ints), LocalSet(data)]);
            let kind = match key {
                "addComponent" => {
                    first = LocalGet(start);
                    if d.contains(ALIGN) {
                        align = Some(2);
                    }
                    if d.contains("III") {
                        sizes = Some(args - 2);
                    }
                    Edit::Component
                }
                "addGroup" => {
                    if d.contains(ALIGN) {
                        align = Some(1);
                    }
                    check!(args, "Group must be non-null");
                    group_state!(args);
                    c.push(LocalSet(tmp));
                    first = LocalGet(tmp);
                    Edit::Group
                }
                "addGap" => {
                    if args == 1 {
                        for i in 2..=4 {
                            num!(i, LocalGet(1));
                        }
                    } else {
                        sizes = Some(1);
                    }
                    Edit::Gap
                }
                "addPreferredGap" => {
                    let pair = d.contains(JC);
                    let pos = if pair { 3 } else { 1 };
                    placement = LocalGet(pos);
                    ordinal!(6, pos);
                    if args > pos {
                        preferred = Some(pos + 1);
                    }
                    if pair {
                        first = LocalGet(1);
                        second = LocalGet(2);
                        Edit::Preferred
                    } else {
                        Edit::Auto
                    }
                }
                "addContainerGap" => {
                    if args == 2 {
                        preferred = Some(1);
                    }
                    Edit::Container
                }
                "linkSize" => {
                    first = LocalGet(args);
                    Edit::Link
                }
                "setHonorsVisibility" => {
                    first = LocalGet(1);
                    second = LocalGet(2);
                    Edit::Visibility
                }
                "replace" => {
                    first = LocalGet(1);
                    second = LocalGet(2);
                    Edit::Replace
                }
                "removeLayoutComponent" => {
                    first = LocalGet(1);
                    Edit::Remove
                }
                _ => bail!("unknown group builder {key}"),
            };
            num!(0, I32Const(kind as i32));
            if let Some(a) = align {
                check!(a, "Alignment must be non-null");
                ordinal!(1, a);
            } else if kind == Edit::Link && args == 2 {
                num!(1, LocalGet(1));
            } else {
                num!(1, I32Const(-1));
            }
            if baseline {
                num!(5, LocalGet(1));
            }
            if kind == Edit::Visibility {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(data),
                    cast(ints),
                    I32Const(5),
                    LocalGet(2),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    ArraySet(ints),
                    End,
                ]);
            }
            if kind == Edit::Link && args == 2 {
                c.extend([LocalGet(1), I32Const(1), I32GtU]);
                guard!(ArgumentError::Axis.message());
            }
            if let Some(p) = sizes {
                for i in 0..3 {
                    num!(2 + i as i32, LocalGet(p + i));
                }
            } else if kind != Edit::Gap {
                num!(2, I32Const(-1));
                if let Some(p) = preferred {
                    num!(3, LocalGet(p));
                    num!(4, LocalGet(p + 1));
                } else {
                    num!(3, I32Const(-1));
                    num!(4, I32Const(if kind == Edit::Preferred { -2 } else { -1 }));
                }
            }
            c.extend([
                LocalGet(state),
                cast(arrays),
                LocalGet(data),
                cast(ints),
                first,
                second,
                placement,
                RefFunc(vf!(AWT, "getParent", "()Ljava/awt/Container;")),
                RefFunc(vf!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                )),
                RefFunc(vf!(CONTAINER, "remove", "(Ljava/awt/Component;)V")),
                Call(l.import(Import::SwingGroupEdit)),
                LocalSet(result),
            ]);
            for e in ArgumentError::ALL {
                c.extend([LocalGet(result), I32Const(e as i32), I32Eq]);
                guard!(e.message());
            }
            if !layout {
                c.push(LocalGet(0));
            }
        } else if key.starts_with("create") {
            let seq = key == "createSequentialGroup";
            let baseline = key == "createBaselineGroup";
            c.extend([
                I32Const(4),
                l.new_array(arrays),
                LocalSet(tmp),
                I32Const(3),
                l.new_array(ints),
                LocalSet(data),
            ]);
            put!(tmp, 0, LocalGet(state));
            put!(tmp, 1, LocalGet(data));
            if seq || baseline || args == 0 {
                num!(
                    0,
                    I32Const(if seq {
                        -1
                    } else if baseline {
                        3
                    } else {
                        0
                    })
                );
            } else {
                check!(1, "alignment must be non null");
                ordinal!(0, 1);
            }
            num!(
                1,
                if baseline {
                    LocalGet(1)
                } else if args == 2 {
                    LocalGet(2)
                } else {
                    I32Const(1)
                }
            );
            num!(2, if baseline { LocalGet(2) } else { I32Const(-1) });
            if seq {
                let id = l.allocate(class, SEQ)?;
                c.push(l.new_object(id));
            } else {
                let par = l.allocate(class, PAR)?;
                let b = l.allocate(class, BASE)?;
                c.extend([
                    LocalGet(data),
                    cast(ints),
                    I32Const(0),
                    ArrayGet(ints),
                    I32Const(3),
                    I32Eq,
                    If(BlockType::Result(PAYLOAD)),
                    l.new_object(b),
                    Else,
                    l.new_object(par),
                    End,
                ]);
            }
            c.extend([
                LocalTee(obj),
                cast(l.classes.load(GROUP)?),
                LocalGet(tmp),
                store(
                    l.classes.load(GROUP)?,
                    slot(l, class, m, GROUP, "state", OBJECTS)?,
                ),
                LocalGet(obj),
            ]);
        } else if let Some(i) = FLAGS.iter().position(|s| key.ends_with(*s)) {
            get!(6);
            c.extend([cast(ints), I32Const(i as i32)]);
            if args == 0 {
                c.push(ArrayGet(ints));
            } else {
                c.extend([LocalGet(1), ArraySet(ints)]);
            }
        } else if key.ends_with("Group") {
            check!(1, "Group must be non-null");
            group_state!(1);
            c.push(LocalSet(tmp));
            put!(
                state,
                if key == "setHorizontalGroup" { 1 } else { 2 },
                LocalGet(tmp)
            );
        } else if key == "getLayoutStyle" {
            get!(5);
        } else if key == "setLayoutStyle" {
            put!(state, 5, LocalGet(1));
        } else if key != "addLayoutComponent" {
            if key == "toString" {
                get!(0);
                c.push(LocalSet(1));
                let chars = l.classes.load("[C")?;
                c.extend([
                    LocalGet(state),
                    cast(arrays),
                    I32Const(7),
                    I32Const(0),
                    l.new_array(chars),
                    ArraySet(arrays),
                ]);
            }
            get!(0);
            c.extend([LocalGet(1), RefEq, I32Eqz]);
            guard!("GroupLayout can only be used with one Container at a time");
            if key.starts_with("getLayoutAlignment") {
                c.push(F32Const(0.5.into()));
            } else if key != "invalidateLayout" {
                let op = match key {
                    "minimumLayoutSize" => 0,
                    "preferredLayoutSize" => 1,
                    "maximumLayoutSize" => 2,
                    "layoutContainer" => 3,
                    "toString" => 4,
                    _ => bail!("unknown GroupLayout method {key}"),
                };
                let inset = "java/awt/Insets";
                c.extend([
                    LocalGet(1),
                    call!(CONTAINER, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(tmp),
                    I32Const(10),
                    l.new_array(ints),
                    LocalSet(data),
                ]);
                for (i, k) in ["top", "left", "bottom", "right"].into_iter().enumerate() {
                    c.extend([LocalGet(data), cast(ints), I32Const(i as i32)]);
                    field(
                        l.classes.load(inset)?,
                        slot(l, class, m, inset, k, "I")?,
                        tmp,
                        &mut c,
                    );
                    c.push(ArraySet(ints));
                }
                for (i, k) in ["getWidth", "getHeight"].into_iter().enumerate() {
                    c.extend([
                        LocalGet(data),
                        cast(ints),
                        I32Const(i as i32 + 4),
                        LocalGet(1),
                        call!(AWT, k, "()I"),
                        ArraySet(ints),
                    ]);
                }
                for (i, k) in ["width", "height"].into_iter().enumerate() {
                    num!(
                        6 + i as i32,
                        I32Const(slot(l, class, m, DIM, k, "I")? as i32)
                    );
                }
                num!(8, I32Const(op));
                c.extend([
                    LocalGet(data),
                    cast(ints),
                    I32Const(9),
                    LocalGet(1),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    ArraySet(ints),
                ]);
                let placement = "javax/swing/LayoutStyle$ComponentPlacement";
                let ty = l.classes.load(placement)?;
                let related = super::sorter::enum_field(l, class, m, placement, "RELATED")?;
                c.extend([
                    Call(l.initialize(ty)),
                    LocalGet(state),
                    cast(arrays),
                    LocalGet(data),
                    cast(ints),
                ]);
                get!(5);
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    Call(l.call(
                        class,
                        &method(style::STYLE, "getInstance", style::GET),
                        false,
                    )?),
                    Else,
                    LocalGet(tmp),
                    End,
                    GlobalGet(related),
                ]);
                for k in ["getMinimumSize", "getPreferredSize", "getMaximumSize"] {
                    c.push(RefFunc(vf!(AWT, k, "()Ljava/awt/Dimension;")));
                }
                c.extend([
                    RefFunc(vf!(AWT, "isVisible", "()Z")),
                    RefFunc(vf!(AWT, "getBaseline", "(II)I")),
                    RefFunc(vf!(
                        AWT,
                        "getBaselineResizeBehavior",
                        "()Ljava/awt/Component$BaselineResizeBehavior;"
                    )),
                    RefFunc(vf!("java/lang/Enum", "ordinal", "()I")),
                    RefFunc(vf!(AWT, "setBounds", "(IIII)V")),
                    RefFunc(vf!(style::STYLE, "getPreferredGap", style::GAP)),
                    RefFunc(vf!(style::STYLE, "getContainerGap", style::CONTAINER)),
                    RefFunc(vf!(AWT, "getName", "()Ljava/lang/String;")),
                    RefFunc(vf!("java/lang/String", "toCharArray", "()[C")),
                    Call(l.import(Import::SwingGroupLayout)),
                    LocalSet(result),
                    LocalSet(result + 2),
                    LocalSet(result + 1),
                    LocalGet(result),
                    If(EMPTY),
                ]);
                locals.extend([ValType::I32; 2]);
                throw(Builtin::IllegalStateException, l, &mut c);
                c.push(End);
                if op == 4 {
                    get!(7);
                    c.push(Call(l.call(
                        class,
                        &method("java/lang/String", "valueOf", "([C)Ljava/lang/String;"),
                        false,
                    )?));
                    put!(state, 7, RefNull(NULL_REF));
                } else if op != 3 {
                    let id = l.allocate(class, DIM)?;
                    let init = l
                        .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                        .context("group layout dimension")?;
                    c.extend([
                        l.new_object(id),
                        LocalTee(obj),
                        LocalGet(result + 1),
                        LocalGet(result + 2),
                        Call(init),
                        LocalGet(obj),
                    ]);
                }
            }
        }
        if layout && (key.starts_with("set") || matches!(key, "linkSize" | "replace")) {
            get!(0);
            let component = unjw_swing::api::component::COMPONENT;
            c.extend([
                RefTestNonNull(HeapType::Concrete(l.classes.load(component)?)),
                If(EMPTY),
            ]);
            // A detached Swing host has no validation root to enqueue.
            get!(0);
            c.extend([
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            get!(0);
            c.extend([call!(AWT, "revalidate", "()V"), End, Else]);
            get!(0);
            c.extend([call!(AWT, "invalidate", "()V"), End]);
            get!(0);
            c.push(call!(AWT, "repaint", "()V"));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
