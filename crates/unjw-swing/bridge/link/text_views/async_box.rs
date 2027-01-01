//! Child layout is scheduled through the overridable queue. A flush task
//! publishes changes to the parent after the pending child tasks.
use super::*;
use unjw_swing::api::{async_box::*, layout_queue as q};
const LIST: &str = "java/util/ArrayList";
const ADD: &str = "(Ljava/lang/Runnable;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if n == ASYNC && k == "getNextVisualPositionFrom" {
        return super::composite_navigation::bind(l, class, m, c);
    }
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! new {($owner:expr,$sig:expr,$idx:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$owner)?;
 let init=l.construct(class,&method($owner,"<init>",$sig),ty,ty)?.context("async view helper")?;
 c.extend([l.new_object(ty),LocalTee($idx),$($v,)*Call(init)]);
 }}}
    macro_rules! set {($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$ty)?)])}}
    macro_rules! get_field {
        ($ty:expr,$id:expr,$key:expr,$sig:expr) => {
            field(
                l.classes.load($ty)?,
                read_slot(l, class, m, $ty, $key, $sig)?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! queue {
        () => {
            c.extend([LocalGet(0), call!(ASYNC, "getLayoutQueue", QUEUE)])
        };
    }
    macro_rules! flush {
        () => {{
            queue!();
            get!("flush", TASK);
            c.push(call!(q::QUEUE, "addTask", ADD));
        }};
    }
    macro_rules! axis {
        () => {
            c.extend([LocalGet(0), call!(ASYNC, "getMajorAxis", "()I")])
        };
    }
    macro_rules! child {
        ($idx:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet($idx),
                call!(ASYNC, "getChildState", GET),
            ])
        };
    }
    macro_rules! count {
        () => {
            c.extend([LocalGet(0), call!(ASYNC, "getViewCount", "()I")])
        };
    }
    macro_rules! next {
        ($idx:expr) => {
            c.extend([
                LocalGet($idx),
                I32Const(1),
                I32Add,
                LocalSet($idx),
                Br(0),
                End,
                End,
            ])
        };
    }
    macro_rules! owner {
        () => {
            get!("owner", OWNER)
        };
    }
    macro_rules! major {
        () => {{
            owner!();
            c.push(call!(ASYNC, "getMajorAxis", "()I"));
        }};
    }
    macro_rules! minor {
        () => {{
            owner!();
            c.push(call!(ASYNC, "getMinorAxis", "()I"));
        }};
    }
    macro_rules! target {
        () => {{
            owner!();
            minor!();
            c.push(call!(ASYNC, "getSpanOnAxis", v::AXIS));
        }};
    }
    let zero = || F32Const(0f32.into());
    match (n, k) {
        (ASYNC, "<init>") => {
            let ty = l.classes.load(VIEW)?;
            let init = l
                .construct(class, &method(VIEW, "<init>", tv::INIT_VIEW), ty, class)?
                .context("async View parent")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            locals.push(PAYLOAD);
            put!("axis", "I", LocalGet(2));
            put!("minorSpan", "F", F32Const(32767f32.into()));
            new!(LIST, "()V", 3);
            put!("stats", STATS, LocalGet(3));
            new!(LOCATOR, OUTER, 3, LocalGet(0));
            put!("locator", TRACK, LocalGet(3));
            new!(FLUSH, OUTER, 3, LocalGet(0));
            put!("flush", TASK, LocalGet(3));
        }
        (ASYNC, "setParent" | "loadChildren") => return super::boxes::bind(l, class, m, c),
        (ASYNC, "getMajorAxis") => get!("axis", "I"),
        (ASYNC, "getMinorAxis") => {
            get!("axis", "I");
            c.push(I32Eqz);
        }
        (ASYNC, "getInsetSpan") => {
            c.extend([LocalGet(1), I32Eqz, If(BlockType::Result(F))]);
            for side in SIDES {
                if side == "Top" {
                    c.push(Else);
                }
                c.extend([LocalGet(0), call!(ASYNC, &format!("get{side}Inset"), "()F")]);
                if matches!(side, "Right" | "Bottom") {
                    c.push(F32Add);
                }
            }
            c.push(End);
        }
        (ASYNC, k) if k.ends_with("Inset") => {
            let key = &k[3..k.len() - 5];
            if k.starts_with("get") {
                get!(key, "F");
            } else {
                put!(key, "F", LocalGet(1));
            }
        }
        (ASYNC, "getEstimatedMajorSpan") => get!("estimated", "Z"),
        (ASYNC, "setEstimatedMajorSpan") => put!("estimated", "Z", LocalGet(1)),
        (ASYNC, "getLayoutQueue") => c.push(stat!(q::QUEUE, "getDefaultQueue", QUEUE)),
        (ASYNC, "createChildState") => {
            locals.push(PAYLOAD);
            new!(STATE, CHILD_INIT, 2, LocalGet(0), LocalGet(1));
            c.push(LocalGet(2));
        }
        (ASYNC, "getViewCount") => {
            get!("stats", STATS);
            c.push(call!(LIST, "size", "()I"));
        }
        (ASYNC, "getChildState") => {
            c.push(LocalGet(1));
            count!();
            c.extend([I32GeU, If(EMPTY), RefNull(NULL_REF), Return, End]);
            get!("stats", STATS);
            c.extend([LocalGet(1), call!(LIST, "get", "(I)Ljava/lang/Object;")]);
        }
        (ASYNC, "getView") => {
            locals.push(PAYLOAD);
            child!(1);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                call!(STATE, "getChildView", v::PARENT),
            ]);
        }
        (ASYNC, "getViewIndex") => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(ASYNC, "getViewIndexAtPosition", v::INDEX),
        ]),
        (ASYNC, "getViewIndexAtPosition") => {
            c.push(LocalGet(2));
            bias!("Backward");
            c.extend([
                RefEq,
                If(EMPTY),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                LocalSet(1),
                End,
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
            ]);
        }
        (ASYNC, "replace") => {
            locals.extend([I, PAYLOAD, PAYLOAD]);
            let views = l.classes.load(v::VIEWS)?;
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(2), I32Eqz, BrIf(1)]);
            get!("stats", STATS);
            c.extend([
                LocalGet(1),
                call!(LIST, "remove", "(I)Ljava/lang/Object;"),
                LocalTee(5),
                call!(STATE, "getChildView", v::PARENT),
                RefNull(NULL_REF),
                call!(VIEW, "setParent", v::SET_PARENT),
                LocalGet(5),
                call!(STATE, "getMajorSpan", "()F"),
                zero(),
                F32Ne,
                If(EMPTY),
                LocalGet(0),
                LocalGet(5),
                LocalGet(5),
                call!(STATE, "getMajorSpan", "()F"),
                F32Neg,
                call!(ASYNC, "majorRequirementChange", MAJOR),
                End,
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            queue!();
            c.extend([
                LocalSet(6),
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(3),
                cast(views),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(0),
                LocalGet(3),
                cast(views),
                LocalGet(4),
                ArrayGet(views),
                call!(ASYNC, "createChildState", MAKE),
                LocalSet(5),
            ]);
            get!("stats", STATS);
            c.extend([
                LocalGet(1),
                LocalGet(4),
                I32Add,
                LocalGet(5),
                call!(LIST, "add", "(ILjava/lang/Object;)V"),
                LocalGet(6),
                LocalGet(5),
                call!(q::QUEUE, "addTask", ADD),
            ]);
            next!(4);
            c.extend([End, LocalGet(6)]);
            get!("flush", TASK);
            c.push(call!(q::QUEUE, "addTask", ADD));
        }
        (ASYNC, "getSpanOnAxis" | "getPreferredSpan" | "getMaximumSpan" | "getMinimumSpan") => {
            c.push(LocalGet(1));
            axis!();
            c.extend([I32Eq, If(BlockType::Result(F))]);
            get!("majorSpan", "F");
            if k != "getSpanOnAxis" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(ASYNC, "getInsetSpan", v::AXIS),
                    F32Add,
                ]);
            }
            c.push(Else);
            match k {
                "getSpanOnAxis" => get!("minorSpan", "F"),
                "getMaximumSpan" => c.push(F32Const((i32::MAX as f32).into())),
                _ => {
                    let pref = k == "getPreferredSpan";
                    let key = if pref { "prefRequest" } else { "minRequest" };
                    get!(key, ITEM);
                    c.extend([
                        RefIsNull,
                        If(BlockType::Result(F)),
                        F32Const((if pref { 30f32 } else { 5f32 }).into()),
                        LocalGet(0),
                        LocalGet(1),
                        call!(ASYNC, "getInsetSpan", v::AXIS),
                        F32Add,
                        Else,
                    ]);
                    get!(key, ITEM);
                    c.extend([
                        call!(STATE, "getChildView", v::PARENT),
                        LocalGet(1),
                        call!(VIEW, k, v::AXIS),
                    ]);
                    if pref {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            call!(ASYNC, "getInsetSpan", v::AXIS),
                            F32Add,
                        ]);
                    }
                    c.push(End);
                }
            }
            c.push(End);
        }
        (ASYNC, "setSize") => {
            for axis in 0..2 {
                c.extend([
                    LocalGet(0),
                    I32Const(axis),
                    LocalGet(1 + axis as u32),
                    call!(ASYNC, "setSpanOnAxis", "(IF)V"),
                ]);
            }
        }
        (ASYNC, "setSpanOnAxis") => {
            locals.extend([I, PAYLOAD]);
            c.extend([
                LocalGet(2),
                LocalGet(0),
                LocalGet(1),
                call!(ASYNC, "getInsetSpan", v::AXIS),
                F32Sub,
                LocalSet(2),
                LocalGet(1),
            ]);
            axis!();
            c.extend([I32Eq, If(EMPTY)]);
            get!("estimated", "Z");
            c.push(If(EMPTY));
            put!("majorSpan", "F", LocalGet(2));
            c.extend([End, Return, End]);
            get!("minorSpan", "F");
            c.extend([LocalGet(2), F32Eq, If(EMPTY), Return, End]);
            put!("minorSpan", "F", LocalGet(2));
            count!();
            c.extend([
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
            ]);
            count!();
            c.extend([I32GeU, BrIf(1)]);
            child!(3);
            let state = l.classes.load(STATE)?;
            c.extend([
                LocalTee(4),
                cast(state),
                I32Const(0),
                store(state, slot(l, class, m, STATE, "childSizeValid", "Z")?),
            ]);
            queue!();
            c.extend([LocalGet(4), call!(q::QUEUE, "addTask", ADD)]);
            next!(3);
            flush!();
        }
        (ASYNC, "majorRequirementChange") => {
            get!("estimated", "Z");
            c.extend([I32Eqz, If(EMPTY), LocalGet(0), cast(class)]);
            get!("majorSpan", "F");
            c.extend([
                LocalGet(2),
                F32Add,
                store(class, slot(l, class, m, n, "majorSpan", "F")?),
                End,
            ]);
            put!("majorChanged", "Z", I32Const(1));
        }
        (ASYNC, "minorRequirementChange") => put!("minorChanged", "Z", I32Const(1)),
        (ASYNC, "flushRequirementChanges") => {
            locals.extend([I, PAYLOAD, PAYLOAD, PAYLOAD, F]);
            count!();
            c.push(If(EMPTY));
            child!(1);
            c.extend([
                LocalTee(2),
                LocalSet(3),
                I32Const(1),
                LocalSet(1),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(1),
            ]);
            count!();
            c.extend([I32GeS, BrIf(1)]);
            child!(1);
            c.push(LocalSet(4));
            for (req, idx) in [("min", 2), ("pref", 3)] {
                get_field!(STATE, 4, req, "F");
                get_field!(STATE, idx, req, "F");
                c.extend([F32Gt, If(EMPTY), LocalGet(4), LocalSet(idx), End]);
            }
            c.extend([
                LocalGet(5),
                LocalGet(4),
                call!(STATE, "getMajorSpan", "()F"),
                F32Add,
                LocalSet(5),
            ]);
            next!(1);
            get!("minorChanged", "Z");
            c.push(If(EMPTY));
            put!("minRequest", ITEM, LocalGet(2));
            put!("prefRequest", ITEM, LocalGet(3));
            c.push(End);
            get!("estimated", "Z");
            c.push(If(EMPTY));
            put!("estimated", "Z", I32Const(0));
            put!("majorSpan", "F", LocalGet(5));
            put!("majorChanged", "Z", I32Const(1));
            c.extend([End, End]);
            get!("majorChanged", "Z");
            get!("minorChanged", "Z");
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getParent", v::PARENT),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                LocalGet(0),
            ]);
            for (a, b) in [
                ("minorChanged", "majorChanged"),
                ("majorChanged", "minorChanged"),
            ] {
                get!(a, "Z");
                get!(b, "Z");
                axis!();
                c.push(Select);
            }
            c.extend([call!(VIEW, "preferenceChanged", v::CHANGED), End]);
            put!("majorChanged", "Z", I32Const(0));
            put!("minorChanged", "Z", I32Const(0));
            c.push(End);
        }
        (ASYNC, "preferenceChanged") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getParent", v::PARENT),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(VIEW, k, v::CHANGED),
                Return,
                End,
                LocalGet(0),
                LocalGet(0),
                LocalGet(1),
                call!(VIEW, "getStartOffset", "()I"),
            ]);
            bias!("Forward");
            c.extend([
                call!(ASYNC, "getViewIndex", v::INDEX),
                call!(ASYNC, "getChildState", GET),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(4),
                call!(STATE, "getChildView", v::PARENT),
                LocalGet(1),
                RefEq,
                If(EMPTY),
                LocalGet(4),
                LocalGet(2),
                LocalGet(3),
                call!(STATE, k, "(ZZ)V"),
            ]);
            queue!();
            c.extend([LocalGet(4), call!(q::QUEUE, "addTask", ADD)]);
            flush!();
            c.push(End);
        }
        (STATE | FLUSH | LOCATOR, "<init>") => {
            put!("owner", OWNER, LocalGet(1));
            if n == STATE {
                put!("child", v::VIEW_TYPE, LocalGet(2));
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    call!(VIEW, "setParent", v::SET_PARENT),
                ]);
            } else if n == LOCATOR {
                locals.push(PAYLOAD);
                for key in ["lastAlloc", "childAlloc"] {
                    new!(RECT, "()V", 2);
                    put!(key, "Ljava/awt/Rectangle;", LocalGet(2));
                }
            }
        }
        (FLUSH, "run") => {
            owner!();
            c.push(call!(ASYNC, "flushRequirementChanges", "()V"));
        }
        (STATE, "getChildView") => get!("child", v::VIEW_TYPE),
        (STATE, "getMajorSpan") => get!("span", "F"),
        (STATE, "getMajorOffset") => get!("offset", "F"),
        (STATE, "setMajorOffset") => put!("offset", "F", LocalGet(1)),
        (STATE, "getMinorSpan" | "getMinorOffset") => {
            get!("max", "F");
            target!();
            c.extend([F32Lt, If(BlockType::Result(F))]);
            if k == "getMinorSpan" {
                get!("max", "F");
                c.push(Else);
                get!("min", "F");
                target!();
                c.push(F32Max);
            } else {
                target!();
                get!("max", "F");
                c.push(F32Sub);
                get!("child", v::VIEW_TYPE);
                minor!();
                c.extend([call!(VIEW, "getAlignment", v::AXIS), F32Mul, Else, zero()]);
            }
            c.push(End);
        }
        (STATE, "isLayoutValid") => {
            get!("majorValid", "Z");
            get!("minorValid", "Z");
            get!("childSizeValid", "Z");
            c.extend([I32And, I32And]);
        }
        (STATE, "preferenceChanged") => {
            for (key, a, b) in [("minorValid", 1, 2), ("majorValid", 2, 1)] {
                c.extend([LocalGet(a), LocalGet(b)]);
                major!();
                c.extend([Select, If(EMPTY)]);
                put!(key, "Z", I32Const(0));
                c.push(End);
            }
            put!("childSizeValid", "Z", I32Const(0));
        }
        (STATE, "run") => {
            c.extend([
                LocalGet(0),
                call!(STATE, "isLayoutValid", "()Z"),
                If(EMPTY),
                Return,
                End,
            ]);
            get!("child", v::VIEW_TYPE);
            c.push(call!(VIEW, "getParent", v::PARENT));
            owner!();
            c.extend([RefEq, If(EMPTY)]);
            for _ in 0..2 {
                c.extend([LocalGet(0), call!(STATE, "updateChild", "()V")]);
            }
            c.push(End);
        }
        (STATE, "updateChild") => {
            locals.extend([PAYLOAD, F]);
            get!("child", v::VIEW_TYPE);
            c.push(LocalSet(1));
            get!("minorValid", "Z");
            c.extend([I32Eqz, If(EMPTY)]);
            for (key, op) in [
                ("min", "getMinimumSpan"),
                ("pref", "getPreferredSpan"),
                ("max", "getMaximumSpan"),
            ] {
                c.extend([LocalGet(0), cast(class), LocalGet(1)]);
                minor!();
                c.extend([
                    call!(VIEW, op, v::AXIS),
                    store(class, slot(l, class, m, n, key, "F")?),
                ]);
            }
            put!("minorValid", "Z", I32Const(1));
            owner!();
            c.extend([
                LocalGet(0),
                call!(ASYNC, "minorRequirementChange", MINOR),
                End,
            ]);
            get!("majorValid", "Z");
            c.extend([I32Eqz, If(EMPTY)]);
            get!("span", "F");
            c.extend([LocalSet(2), LocalGet(0), cast(class), LocalGet(1)]);
            major!();
            c.extend([
                call!(VIEW, "getPreferredSpan", v::AXIS),
                store(class, slot(l, class, m, n, "span", "F")?),
            ]);
            put!("majorValid", "Z", I32Const(1));
            owner!();
            c.push(LocalGet(0));
            get!("span", "F");
            c.extend([
                LocalGet(2),
                F32Sub,
                call!(ASYNC, "majorRequirementChange", MAJOR),
                End,
            ]);
            get!("childSizeValid", "Z");
            c.extend([I32Eqz, If(EMPTY)]);
            put!("childSizeValid", "Z", I32Const(1));
            c.push(LocalGet(1));
            for (a, b) in [
                ("getMinorSpan", "getMajorSpan"),
                ("getMajorSpan", "getMinorSpan"),
            ] {
                c.extend([
                    LocalGet(0),
                    call!(STATE, a, "()F"),
                    LocalGet(0),
                    call!(STATE, b, "()F"),
                ]);
                major!();
                c.push(Select);
            }
            c.extend([call!(VIEW, "setSize", "(FF)V"), End]);
        }
        (ASYNC, "getChildAllocation") => {
            get!("locator", TRACK);
            c.extend([LocalGet(1), LocalGet(2), call!(LOCATOR, k, v::ALLOC)]);
        }
        (ASYNC, "updateLayout") => {
            get!("locator", TRACK);
            c.extend([
                LocalGet(0),
                I32Const(0),
                call!(ASYNC, "getChildState", GET),
                call!(LOCATOR, "childChanged", MINOR),
            ]);
        }
        (ASYNC, "modelToView") => {
            locals.push(I);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                call!(ASYNC, "getViewIndex", v::INDEX),
                LocalSet(4),
                LocalGet(0),
                LocalGet(4),
                call!(ASYNC, "getView", v::CHILD),
                LocalGet(1),
                LocalGet(0),
                LocalGet(4),
                LocalGet(2),
                call!(ASYNC, "getChildAllocation", v::ALLOC),
                LocalGet(3),
                call!(VIEW, k, ONE_VIEW),
            ]);
        }
        (ASYNC, "viewToModel") => {
            locals.push(I);
            get!("locator", TRACK);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(LOCATOR, "getViewIndexAtPoint", v::AT),
                LocalSet(5),
                LocalGet(0),
                LocalGet(5),
                call!(ASYNC, "getView", v::CHILD),
                LocalGet(1),
                LocalGet(2),
                LocalGet(0),
                LocalGet(5),
                LocalGet(3),
                call!(ASYNC, "getChildAllocation", v::ALLOC),
                LocalGet(4),
                call!(VIEW, k, v::TO_MODEL),
            ]);
        }
        (ASYNC, "paint") => {
            get!("locator", TRACK);
            c.extend([
                LocalGet(2),
                call!(LOCATOR, "setAllocation", "(Ljava/awt/Shape;)V"),
            ]);
            get!("locator", TRACK);
            c.extend([
                LocalGet(1),
                call!(LOCATOR, "paintChildren", "(Ljava/awt/Graphics;)V"),
            ]);
        }
        (LOCATOR, "setAllocation") => {
            locals.push(PAYLOAD);
            set!(
                "lastAlloc",
                "Ljava/awt/Rectangle;",
                LocalGet(1),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalTee(2)
            );
            owner!();
            rect!(2, "width");
            c.push(F32ConvertI32S);
            rect!(2, "height");
            c.extend([F32ConvertI32S, call!(ASYNC, "setSize", "(FF)V")]);
        }
        (LOCATOR, "childChanged") => put!("lastValidOffset", ITEM, LocalGet(1)),
        (LOCATOR, "getViewIndexAtPoint") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(LOCATOR, "setAllocation", "(Ljava/awt/Shape;)V"),
            ]);
            get!("lastAlloc", "Ljava/awt/Rectangle;");
            c.extend([LocalSet(4), LocalGet(0)]);
            major!();
            c.extend([If(BlockType::Result(F)), LocalGet(2)]);
            rect!(4, "y");
            c.extend([F32ConvertI32S, F32Sub, Else, LocalGet(1)]);
            rect!(4, "x");
            c.extend([
                F32ConvertI32S,
                F32Sub,
                End,
                call!(LOCATOR, "getViewIndexAtVisualOffset", "(F)I"),
            ]);
        }
        (LOCATOR, "getViewIndexAtVisualOffset") => {
            locals.extend([I, PAYLOAD, F]);
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(2)]);
            owner!();
            c.extend([call!(ASYNC, "getViewCount", "()I"), I32GeU, BrIf(1)]);
            owner!();
            c.extend([
                LocalGet(2),
                call!(ASYNC, "getChildState", GET),
                LocalTee(3),
                LocalGet(4),
                call!(STATE, "setMajorOffset", "(F)V"),
                LocalGet(4),
                LocalGet(3),
                call!(STATE, "getMajorSpan", "()F"),
                F32Add,
                LocalTee(4),
                LocalGet(1),
                F32Gt,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
            ]);
            next!(2);
            c.extend([LocalGet(2), I32Const(1), I32Sub]);
        }
        (LOCATOR, "getChildAllocation") => {
            let full = m.descriptor == v::ALLOC;
            if full {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    call!(LOCATOR, "setAllocation", "(Ljava/awt/Shape;)V"),
                ]);
            } else {
                locals.push(PAYLOAD);
            }
            locals.extend([I, PAYLOAD, F]);
            get!("lastAlloc", "Ljava/awt/Rectangle;");
            c.extend([
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(1),
                I32GeS,
                BrIf(1),
                LocalGet(5),
            ]);
            owner!();
            c.extend([
                LocalGet(3),
                call!(ASYNC, "getChildState", GET),
                call!(STATE, "getMajorSpan", "()F"),
                F32Add,
                LocalSet(5),
            ]);
            next!(3);
            owner!();
            c.extend([
                LocalGet(1),
                call!(ASYNC, "getChildState", GET),
                LocalTee(4),
                LocalGet(5),
                call!(STATE, "setMajorOffset", "(F)V"),
                LocalGet(4),
                call!(STATE, "run", "()V"),
            ]);
            put!("lastValidOffset", ITEM, LocalGet(4));
            get!("childAlloc", "Ljava/awt/Rectangle;");
            for (key, h, v) in [
                ("x", "getMajorOffset", "getMinorOffset"),
                ("y", "getMinorOffset", "getMajorOffset"),
                ("width", "getMajorSpan", "getMinorSpan"),
                ("height", "getMinorSpan", "getMajorSpan"),
            ] {
                c.extend([
                    LocalGet(4),
                    call!(STATE, v, "()F"),
                    LocalGet(4),
                    call!(STATE, h, "()F"),
                ]);
                major!();
                c.extend([Select, I32TruncSatF32S]);
                if matches!(key, "x" | "y") {
                    rect!(2, key);
                    c.push(I32Add);
                    owner!();
                    c.extend([
                        call!(
                            ASYNC,
                            if key == "x" {
                                "getLeftInset"
                            } else {
                                "getRightInset"
                            },
                            "()F"
                        ),
                        I32TruncSatF32S,
                        I32Add,
                    ]);
                }
            }
            c.push(call!(RECT, "setBounds", "(IIII)V"));
            get!("childAlloc", "Ljava/awt/Rectangle;");
        }
        (LOCATOR, "paintChildren") => {
            locals.extend([I, PAYLOAD]);
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(2)]);
            owner!();
            c.extend([
                call!(ASYNC, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(LOCATOR, "getChildAllocation", "(I)Ljava/awt/Shape;"),
                LocalSet(3),
            ]);
            owner!();
            c.extend([
                LocalGet(2),
                call!(ASYNC, "getView", v::CHILD),
                LocalGet(1),
                LocalGet(3),
                call!(VIEW, "paint", PAINT),
            ]);
            next!(2);
        }
        _ => bail!("unknown async view method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
