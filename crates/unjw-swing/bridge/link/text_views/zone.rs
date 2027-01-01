//! The visible zones own Positions, so unloaded zones follow document edits.
use super::*;
use unjw_swing::api::{
    async_box::ASYNC,
    highlighter::POS,
    text::{CREATE_POS, DOC_EVENT, POSITION},
    zone::{GROUP, NEW_ZONE, OWNER_TYPE, VEC, ZONE, ZONES, ZONE_INIT},
};
const VECTOR: &str = "java/util/Vector";
const OFFSET: &str = "()I";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! parent {($base:expr,$sig:expr $(,$arg:expr)*)=>{{
     let id=l.classes.load($base)?;
     let init=l.construct(class,&method($base,"<init>",$sig),id,class)?.context("zone parent")?;
     c.extend([LocalGet(0),$($arg,)*Call(init)]);
 }}}
    macro_rules! zones {
        () => {
            get!("loadedZones", VEC)
        };
    }
    macro_rules! begin {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getStartOffset", OFFSET)])
        };
    }
    macro_rules! finish {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getEndOffset", OFFSET)])
        };
    }
    macro_rules! count {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getViewCount", OFFSET)])
        };
    }
    macro_rules! child {
        ($i:expr) => {
            c.extend([LocalGet(0), LocalGet($i), call!(VIEW, "getView", v::CHILD)])
        };
    }
    macro_rules! element {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getElement", v::GET_ELEMENT)])
        };
    }
    macro_rules! backwards {
        () => {{
            c.push(LocalGet(2));
            bias!("Backward");
            c.extend([
                RefEq,
                LocalGet(1),
                I32Const(0),
                I32GtS,
                I32And,
                If(EMPTY),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                LocalSet(1),
                End,
            ]);
        }};
    }
    match (n, k) {
        (ZONES, "<init>") => {
            parent!(tv::BOX_VIEW, tv::AXIS_INIT, LocalGet(1), LocalGet(2));
            put!("maxZoneSize", "I", I32Const(8192));
            put!("maxZonesLoaded", "I", I32Const(3));
            let vec = l.allocate(class, VECTOR)?;
            let init = l
                .construct(class, &method(VECTOR, "<init>", "()V"), vec, vec)?
                .context("loaded zones")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(vec), LocalTee(3), Call(init)]);
            put!("loadedZones", VEC, LocalGet(3));
        }
        (ZONES, "setMaximumZoneSize") => put!("maxZoneSize", "I", LocalGet(1)),
        (ZONES, "getMaximumZoneSize") => get!("maxZoneSize", "I"),
        (ZONES, "getMaxZonesLoaded") => get!("maxZonesLoaded", "I"),
        (ZONES, "setMaxZonesLoaded") => {
            c.extend([LocalGet(1), I32Const(1), I32LtS, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit!("ZoneView.setMaxZonesLoaded must be greater than 0."),
                &mut c,
            );
            c.push(End);
            put!("maxZonesLoaded", "I", LocalGet(1));
            c.extend([LocalGet(0), call!(ZONES, "unloadOldZones", "()V")]);
        }
        (ZONES, "isZoneLoaded") => c.extend([
            LocalGet(1),
            call!(VIEW, "getViewCount", OFFSET),
            I32Const(0),
            I32GtS,
        ]),
        (ZONES, "zoneWasLoaded") => {
            zones!();
            c.extend([
                LocalGet(1),
                call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                LocalGet(0),
                call!(ZONES, "unloadOldZones", "()V"),
            ]);
        }
        (ZONES, "unloadOldZones") => {
            c.extend([Block(EMPTY), Loop(EMPTY)]);
            zones!();
            c.extend([
                call!(VECTOR, "size", OFFSET),
                LocalGet(0),
                call!(ZONES, "getMaxZonesLoaded", OFFSET),
                I32LeS,
                BrIf(1),
                LocalGet(0),
            ]);
            zones!();
            c.extend([
                I32Const(0),
                call!(VECTOR, "remove", "(I)Ljava/lang/Object;"),
                call!(ZONES, "unloadZone", v::SET_PARENT),
                Br(0),
                End,
                End,
            ]);
        }
        (ZONES, "unloadZone") => c.extend([LocalGet(1), call!(VIEW, "removeAll", "()V")]),
        (ZONES, "createZone") => {
            locals.push(PAYLOAD);
            let zone = l.allocate(class, ZONE)?;
            let init = l
                .construct(class, &method(ZONE, "<init>", ZONE_INIT), zone, zone)?
                .context("zone")?;
            c.extend([l.new_object(zone), LocalTee(3), LocalGet(0)]);
            element!();
            for i in 1..=2 {
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getDocument", GET_DOC),
                    LocalGet(i),
                    call!(DOC, "createPosition", CREATE_POS),
                ]);
            }
            c.extend([Call(init), LocalGet(3)]);
        }
        (ZONES, "loadChildren") => {
            c.extend([LocalGet(0), LocalGet(0)]);
            begin!();
            finish!();
            c.extend([
                call!(ZONES, "createZone", NEW_ZONE),
                call!(VIEW, "append", v::SET_PARENT),
                LocalGet(0),
                I32Const(0),
            ]);
            begin!();
            finish!();
            c.push(call!(ZONES, "splitZone", "(III)V"));
        }
        (ZONES, "zoneArray") => {
            let arr = l.classes.load(v::VIEWS)?;
            c.extend([LocalGet(1), l.new_array(arr)]);
        }
        (ZONES, "splitZone") => {
            c.extend([LocalGet(3), LocalGet(2), I32Sub]);
            get!("maxZoneSize", "I");
            c.extend([
                I32LeS,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                LocalGet(0),
            ]);
            element!();
            c.extend([LocalGet(2), LocalGet(3)]);
            get!("maxZoneSize", "I");
            c.extend([
                RefFunc(vf!(ELEMENT, "getElementIndex", "(I)I")),
                RefFunc(vf!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;")),
                RefFunc(vf!(ELEMENT, "getStartOffset", OFFSET)),
                RefFunc(vf!(ELEMENT, "getEndOffset", OFFSET)),
                RefFunc(vf!(ZONES, "zoneArray", GROUP)),
                RefFunc(vf!(ZONES, "createZone", NEW_ZONE)),
                Call(l.import(Import::SwingZoneSplit)),
                call!(VIEW, "replace", v::REPLACE),
            ]);
        }
        (ZONES, "getViewIndexAtPosition") => {
            locals.extend([I, PAYLOAD]);
            c.push(LocalGet(1));
            finish!();
            c.extend([I32Eq, If(EMPTY)]);
            count!();
            c.extend([
                I32Const(1),
                I32Sub,
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
            ]);
            count!();
            c.extend([I32GeS, BrIf(1)]);
            child!(2);
            c.extend([
                LocalTee(3),
                call!(VIEW, "getStartOffset", OFFSET),
                LocalGet(1),
                I32LeS,
                LocalGet(3),
                call!(VIEW, "getEndOffset", OFFSET),
                LocalGet(1),
                I32GtS,
                I32And,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        (ZONES, "getViewIndex") => {
            backwards!();
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(ZONES, "getViewIndexAtPosition", "(I)I"),
            ]);
        }
        (ZONES, "updateChildren") => c.push(I32Const(0)),
        (ZONES, "insertUpdate" | "removeUpdate") => {
            if k == "insertUpdate" {
                locals.extend([I, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.virtual_call(class, &method(DOC_EVENT, "getOffset", OFFSET), true)?
                            .0,
                    ),
                    call!(ZONES, "getViewIndexAtPosition", "(I)I"),
                    LocalTee(4),
                    I32Const(0),
                    I32GeS,
                    If(EMPTY),
                ]);
                child!(4);
                c.extend([
                    LocalSet(5),
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(5),
                    call!(VIEW, "getStartOffset", OFFSET),
                    LocalGet(5),
                    call!(VIEW, "getEndOffset", OFFSET),
                    call!(ZONES, "splitZone", "(III)V"),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(tv::BOX_VIEW, k, d),
            ]);
        }
        (ZONE, "<init>") => {
            parent!(
                ASYNC,
                tv::AXIS_INIT,
                LocalGet(2),
                LocalGet(1),
                call!(tv::BOX_VIEW, "getAxis", "()I")
            );
            put!("owner", OWNER_TYPE, LocalGet(1));
            put!("start", POS, LocalGet(3));
            put!("end", POS, LocalGet(4));
        }
        (ZONE, "getStartOffset" | "getEndOffset") => {
            get!(
                if k == "getStartOffset" {
                    "start"
                } else {
                    "end"
                },
                POS
            );
            c.push(Call(
                l.virtual_call(class, &method(POSITION, "getOffset", "()I"), true)?
                    .0,
            ));
        }
        (ZONE, "isLoaded") => {
            count!();
            c.extend([I32Eqz, I32Eqz]);
        }
        (ZONE, "unload") => c.extend([
            LocalGet(0),
            I32Const(1),
            call!(ASYNC, "setEstimatedMajorSpan", "(Z)V"),
            LocalGet(0),
            call!(VIEW, "removeAll", "()V"),
        ]),
        (ZONE, "getAttributes") => {
            get!("owner", OWNER_TYPE);
            c.push(call!(VIEW, k, d));
        }
        (ZONE, "getViewIndex") => {
            backwards!();
            element!();
            c.extend([LocalGet(1), call!(ELEMENT, "getElementIndex", "(I)I")]);
            element!();
            begin!();
            c.extend([call!(ELEMENT, "getElementIndex", "(I)I"), I32Sub]);
        }
        (ZONE, "loadChildren" | "load") => {
            if k == "load" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(ZONE, "isLoaded", "()Z"),
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(0),
                    call!(VIEW, "getViewFactory", "()Ljavax/swing/text/ViewFactory;"),
                    LocalSet(1),
                ]);
            }
            locals.extend([I, I, PAYLOAD]);
            c.extend([
                LocalGet(0),
                I32Const(1),
                call!(ASYNC, "setEstimatedMajorSpan", "(Z)V"),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            element!();
            begin!();
            c.extend([call!(ELEMENT, "getElementIndex", "(I)I"), LocalSet(2)]);
            element!();
            finish!();
            c.extend([
                call!(ELEMENT, "getElementIndex", "(I)I"),
                LocalGet(2),
                I32Sub,
                LocalSet(3),
            ]);
            if k == "loadChildren" {
                c.push(LocalGet(1));
                element!();
                c.extend([
                    LocalGet(2),
                    call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                    call!(v::FACTORY, "create", tv::CREATE),
                    LocalTee(4),
                    LocalGet(0),
                    call!(VIEW, "setParent", v::SET_PARENT),
                    LocalGet(0),
                ]);
                for axis in 0..=1 {
                    c.extend([
                        LocalGet(4),
                        I32Const(axis),
                        call!(VIEW, "getPreferredSpan", v::AXIS),
                        LocalGet(3),
                        F32ConvertI32S,
                        F32Const((if axis == 0 { 1f32 } else { 0f32 }).into()),
                        LocalGet(0),
                        call!(ASYNC, "getMajorAxis", OFFSET),
                        I32Const(axis),
                        I32Eq,
                        Select,
                        if axis == 0 { F32Mul } else { F32Add },
                    ]);
                }
                c.push(call!(VIEW, "setSize", "(FF)V"));
            } else {
                let arr = l.classes.load(v::VIEWS)?;
                locals.push(I);
                c.extend([
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    l.new_array(arr),
                    LocalSet(4),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(5),
                    LocalGet(3),
                    I32GtS,
                    BrIf(1),
                    LocalGet(4),
                    cast(arr),
                    LocalGet(5),
                    LocalGet(1),
                ]);
                element!();
                c.extend([
                    LocalGet(2),
                    LocalGet(5),
                    I32Add,
                    call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                    call!(v::FACTORY, "create", tv::CREATE),
                    ArraySet(arr),
                    LocalGet(5),
                    I32Const(1),
                    I32Add,
                    LocalSet(5),
                    Br(0),
                    End,
                    End,
                    LocalGet(0),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(4),
                    call!(VIEW, "replace", v::REPLACE),
                ]);
                get!("owner", OWNER_TYPE);
                c.extend([LocalGet(0), call!(ZONES, "zoneWasLoaded", v::SET_PARENT)]);
            }
        }
        (ZONE, "paint" | "modelToView" | "viewToModel") => {
            c.extend([LocalGet(0), call!(ZONE, "load", "()V")]);
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(direct!(ASYNC, k, d));
        }
        (ZONE, "insertUpdate" | "removeUpdate" | "changedUpdate" | "flushRequirementChanges") => {
            c.extend([LocalGet(0), call!(ZONE, "isLoaded", "()Z"), If(EMPTY)]);
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.extend([direct!(ASYNC, k, d), End]);
        }
        (ZONE, "updateChildren") => {
            use unjw_swing::api::text::{ELEMENT_ARRAY, ELEMENT_CHANGE};
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            let views = l.classes.load(v::VIEWS)?;
            let index = l
                .virtual_call(class, &method(ELEMENT_CHANGE, "getIndex", OFFSET), true)?
                .0;
            locals.extend([I, I, I, PAYLOAD, I, I, PAYLOAD, I]);
            element!();
            begin!();
            c.extend([call!(ELEMENT, "getElementIndex", "(I)I"), LocalSet(4)]);
            element!();
            finish!();
            c.extend([
                I32Const(1),
                I32Sub,
                call!(ELEMENT, "getElementIndex", "(I)I"),
                LocalSet(5),
                LocalGet(1),
                Call(index),
                LocalTee(6),
                LocalGet(4),
                I32GeS,
                LocalGet(6),
                LocalGet(5),
                I32LeS,
                I32And,
                If(EMPTY),
                LocalGet(5),
                LocalGet(4),
                I32Sub,
                I32Const(1),
                I32Add,
                LocalSet(5),
            ]);
            for (name, i) in [("getChildrenRemoved", 8), ("getChildrenAdded", 9)] {
                let read = l
                    .virtual_call(
                        class,
                        &method(ELEMENT_CHANGE, name, "()[Ljavax/swing/text/Element;"),
                        true,
                    )?
                    .0;
                c.extend([
                    LocalGet(1),
                    Call(read),
                    LocalTee(7),
                    cast(arr),
                    ArrayLen,
                    LocalGet(5),
                    stat!("java/lang/Math", "min", "(II)I"),
                    LocalSet(i),
                ]);
            }
            c.extend([
                LocalGet(9),
                l.new_array(views),
                LocalSet(10),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(11),
                LocalGet(9),
                I32GeS,
                BrIf(1),
                LocalGet(10),
                cast(views),
                LocalGet(11),
                LocalGet(3),
                LocalGet(7),
                cast(arr),
                LocalGet(11),
                ArrayGet(arr),
                call!(v::FACTORY, "create", tv::CREATE),
                ArraySet(views),
                LocalGet(11),
                I32Const(1),
                I32Add,
                LocalSet(11),
                Br(0),
                End,
                End,
                LocalGet(0),
                LocalGet(6),
                LocalGet(4),
                I32Sub,
                LocalGet(8),
                LocalGet(10),
                call!(VIEW, "replace", v::REPLACE),
                End,
                I32Const(1),
            ]);
        }
        _ => bail!("unknown zone method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
