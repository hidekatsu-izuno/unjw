use super::*;
const TOOLKIT: &str = "java/awt/Toolkit";
const LIST: &str = "java/util/ArrayList";
const MASKS: &str = "Ljava/util/ArrayList;";
const LONG: &str = "java/lang/Long";
const EVENT: &str = "java/awt/AWTEvent";
const UPDATE: &str = "(JJ)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if k != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! new {
        ($ty:expr,$id:expr) => {{
            let ty = l.allocate(class, $ty)?;
            let ctor = l
                .construct(class, &method($ty, "<init>", "()V"), ty, ty)?
                .context("layer controller")?;
            c.extend([l.new_object(ty), LocalTee($id), Call(ctor)]);
        }};
    }
    macro_rules! event {
        () => {
            c.extend([
                LocalGet(1),
                call!(EVENT, "getID", "()I"),
                Call(l.import(Import::SwingLayerEvent)),
            ])
        };
    }
    macro_rules! controller {
        () => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: LAYER.into(),
                    name: "eventController".into(),
                    descriptor: CTL.into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    match (n, k) {
        (LAYER, "<clinit>") => {
            locals.push(PAYLOAD);
            new!(CONTROLLER, 0);
            c.extend([LocalGet(0), GlobalSet(controller!())]);
        }
        (LAYER, "setLayerEventMask") => {
            locals.push(ValType::I64);
            get!("eventMask", "J");
            c.push(LocalSet(2));
            put!("eventMask", "J", LocalGet(1));
            c.extend([
                LocalGet(0),
                Call(
                    l.string_literal(&"layerEventMask".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(2),
                LocalGet(1),
                call!(AWT, "firePropertyChange", "(Ljava/lang/String;JJ)V"),
                LocalGet(2),
                LocalGet(1),
                I64Ne,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                call!(AWT, "disableEvents", "(J)V"),
                LocalGet(0),
                LocalGet(1),
                call!(AWT, "enableEvents", "(J)V"),
                LocalGet(0),
                call!(AWT, "isDisplayable", "()Z"),
                If(EMPTY),
                GlobalGet(controller!()),
                LocalGet(2),
                LocalGet(1),
                call!(CONTROLLER, "updateAWTEventListener", UPDATE),
                End,
                End,
            ]);
        }
        (LAYER, "addNotify" | "removeNotify") => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(COMPONENT, k, "()V"), false)?
                        .0,
                ),
                GlobalGet(controller!()),
            ]);
            if k == "addNotify" {
                c.push(I64Const(0));
            }
            get!("eventMask", "J");
            if k == "removeNotify" {
                c.push(I64Const(0));
            }
            c.push(call!(CONTROLLER, "updateAWTEventListener", UPDATE));
        }
        (CONTROLLER, "<init>") => {
            locals.push(PAYLOAD);
            new!(LIST, 1);
            put!("layerMaskList", MASKS, LocalGet(1));
        }
        (CONTROLLER, "updateAWTEventListener") => {
            locals.extend([ValType::I32, ValType::I64, PAYLOAD]);
            for (id, op) in [(1, "remove"), (2, "add")] {
                c.extend([LocalGet(id), I64Eqz, I32Eqz, If(EMPTY)]);
                get!("layerMaskList", MASKS);
                c.extend([
                    LocalGet(id),
                    stat!(LONG, "valueOf", "(J)Ljava/lang/Long;"),
                    call!(LIST, op, "(Ljava/lang/Object;)Z"),
                    Drop,
                    End,
                ]);
            }
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(3)]);
            get!("layerMaskList", MASKS);
            c.extend([call!(LIST, "size", "()I"), I32GeS, BrIf(1), LocalGet(4)]);
            get!("layerMaskList", MASKS);
            c.extend([
                LocalGet(3),
                call!(LIST, "get", "(I)Ljava/lang/Object;"),
                call!(LONG, "longValue", "()J"),
                I64Or,
                LocalSet(4),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(4),
                I64Const(63 | (1 << 11) | (7 << 15)),
                I64And,
                LocalTee(4),
            ]);
            get!("currentEventMask", "J");
            c.extend([
                I64Eq,
                If(EMPTY),
                Return,
                End,
                stat!(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                LocalTee(5),
                LocalGet(0),
                call!(
                    TOOLKIT,
                    "removeAWTEventListener",
                    "(Ljava/awt/event/AWTEventListener;)V"
                ),
                LocalGet(4),
                I64Eqz,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                LocalGet(0),
                LocalGet(4),
                call!(
                    TOOLKIT,
                    "addAWTEventListener",
                    "(Ljava/awt/event/AWTEventListener;J)V"
                ),
                End,
            ]);
            put!("currentEventMask", "J", LocalGet(4));
        }
        (CONTROLLER, "eventDispatched") => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I64]);
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
            ]);
            let ty = l.classes.load(AWT)?;
            l.type_test(ty, &mut c);
            c.extend([I32Eqz, If(EMPTY), Return, End]);
            event!();
            c.extend([LocalSet(4), Block(EMPTY), Loop(EMPTY), LocalGet(2)]);
            let ty = l.classes.load(LAYER)?;
            l.type_test(ty, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(2),
                call!(LAYER, "getUI", GET_UI),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                LocalGet(2),
                call!(LAYER, "getLayerEventMask", "()J"),
                LocalGet(4),
                I64And,
                I64Eqz,
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(1),
            ]);
            let ty = l.classes.load("java/awt/event/InputEvent")?;
            l.type_test(ty, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(1),
                call!("java/awt/event/InputEvent", "isConsumed", "()Z"),
                If(EMPTY),
                Return,
                End,
                End,
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                call!(UI, k, DISPATCH),
                End,
                End,
                LocalGet(2),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                BrIf(0),
                End,
                End,
            ]);
        }
        (UI, "eventDispatched") => {
            for &(kind, ty) in PROCESS {
                let ty_name = format!("java/awt/event/{ty}Event");
                let id = l.classes.load(&ty_name)?;
                c.push(LocalGet(1));
                l.type_test(id, &mut c);
                c.push(If(EMPTY));
                let mask = match kind {
                    "Mouse" => 16,
                    "MouseMotion" => 32,
                    "MouseWheel" => 1 << 17,
                    "Hierarchy" => 1 << 15,
                    "HierarchyBounds" => 1 << 16,
                    _ => 0,
                };
                if mask != 0 {
                    event!();
                    c.extend([I64Const(mask), I64Eq, If(EMPTY)]);
                }
                let (key, descr) = process(kind, ty);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(UI, &key, &descr),
                    Return,
                ]);
                if mask != 0 {
                    c.push(End);
                }
                c.push(End);
                if kind == "MouseWheel" {
                    c.push(LocalGet(1));
                    let id = l.classes.load("java/awt/event/MouseEvent")?;
                    l.type_test(id, &mut c);
                    c.extend([If(EMPTY), Return, End]);
                }
            }
        }
        _ => bail!("unknown layer event method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
