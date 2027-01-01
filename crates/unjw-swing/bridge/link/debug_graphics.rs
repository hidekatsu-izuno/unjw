//! A Graphics decorator. Delegate virtually to preserve application Graphics
//! implementations and isolate changes made through create().
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    debug_graphics::{COLOR, CTOR, DEBUG, G, GRAPHICS, INIT, OPTIONS, OUTPUT},
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const SYS: &str = "java/lang/System";
const STREAM: &str = "java/io/PrintStream";
const STRING: &str = "java/lang/String";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const IMAGE: &str = "java/awt/image/BufferedImage";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let d = m.descriptor.as_str();
    let next = 1 + l.signature(d)?.params.len() as u32;
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$sig)?)])}}
    macro_rules! call {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $sig), false)?
                    .0,
            )
        };
    }
    macro_rules! global {
        ($owner:expr,$name:expr,$sig:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: $owner.into(),
                    name: $name.into(),
                    descriptor: $sig.into(),
                },
                true,
                $owner == DEBUG,
            )?
            .index
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! value {
        ($sig:expr) => {
            Call(l.call(
                class,
                &method(STRING, "valueOf", &format!("({})Ljava/lang/String;", $sig)),
                false,
            )?)
        };
    }
    macro_rules! draw {
        () => {{
            get!("graphics", G);
            c.extend((1..next).map(LocalGet));
            c.push(call!(GRAPHICS, k, d));
        }};
    }
    if k == "<clinit>" {
        let color = l.classes.load("java/awt/Color")?;
        let system = l.classes.load(SYS)?;
        c.extend([
            Call(l.initialize(color)),
            GlobalGet(global!("java/awt/Color", "red", COLOR)),
            GlobalSet(global!(DEBUG, "flashColor", COLOR)),
            I32Const(100),
            GlobalSet(global!(DEBUG, "flashTime", "I")),
            I32Const(2),
            GlobalSet(global!(DEBUG, "flashCount", "I")),
            Call(l.initialize(system)),
            GlobalGet(global!(SYS, "out", OUTPUT)),
            GlobalSet(global!(DEBUG, "logStream", OUTPUT)),
        ]);
    } else if let Some(&(name, _, sig)) = OPTIONS.iter().find(|p| p.0 == k || p.1 == k) {
        // These static methods can run before the first decorator is created.
        // Set the defaults before storing any application-provided options.
        c.push(Call(l.initialize(class)));
        let index = global!(DEBUG, name, sig);
        if name == k {
            c.push(GlobalGet(index));
        } else {
            c.extend([LocalGet(0), GlobalSet(index)]);
        }
    } else {
        nonnull(0, l, &mut c);
        match (n, k) {
            (COMPONENT, "setDebugGraphicsOptions") => {
                c.extend([LocalGet(1), I32Eqz, If(E), Return, End]);
                put!(
                    "debugOptions",
                    "I",
                    LocalGet(1),
                    I32Const(0),
                    LocalGet(1),
                    I32Const(0),
                    I32GtS,
                    Select
                );
            }
            (COMPONENT, "shouldDebugGraphics") => {
                locals.extend([PAYLOAD, I]);
                c.extend([
                    LocalGet(0),
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(class)),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "getDebugGraphicsOptions", "()I"),
                    I32Or,
                    LocalSet(2),
                    LocalGet(1),
                    call!(COMPONENT, "getParent", "()Ljava/awt/Container;"),
                    LocalSet(1),
                    Br(0),
                    End,
                    End,
                    LocalGet(2),
                ]);
            }
            (COMPONENT, "getGraphics") => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let ty = l.allocate(class, DEBUG)?;
                let init = l
                    .construct(class, &method(DEBUG, "<init>", INIT), ty, ty)?
                    .context("debug graphics")?;
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(class, &method("java/awt/Component", k, d), false)?
                            .0,
                    ),
                    LocalSet(1),
                    LocalGet(0),
                    call!(COMPONENT, "shouldDebugGraphics", "()I"),
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    Return,
                    End,
                    Call(l.initialize(ty)),
                    l.new_object(ty),
                    LocalTee(2),
                    LocalGet(1),
                    LocalGet(0),
                    Call(init),
                    LocalGet(2),
                ]);
            }
            (DEBUG, "<init>") => {
                let parent = l.classes.load(GRAPHICS)?;
                if let Some(init) =
                    l.construct(class, &method(GRAPHICS, "<init>", "()V"), parent, class)?
                {
                    c.extend([LocalGet(0), Call(init)]);
                }
                let counter = global!(DEBUG, "nextID", "I");
                put!("graphicsID", "I", GlobalGet(counter));
                c.extend([GlobalGet(counter), I32Const(1), I32Add, GlobalSet(counter)]);
                if d == "()V" {
                    locals.push(PAYLOAD);
                    let ty = l.allocate(class, IMAGE)?;
                    let init = l
                        .construct(class, &method(IMAGE, "<init>", "(III)V"), ty, ty)?
                        .context("debug drawing surface")?;
                    c.extend([
                        Call(l.initialize(ty)),
                        l.new_object(ty),
                        LocalTee(1),
                        I32Const(1),
                        I32Const(1),
                        I32Const(1),
                        Call(init),
                    ]);
                    put!(
                        "graphics",
                        G,
                        LocalGet(1),
                        call!(IMAGE, "createGraphics", "()Ljava/awt/Graphics2D;")
                    );
                } else {
                    put!("graphics", G, LocalGet(1));
                    if d == INIT {
                        c.extend([
                            LocalGet(0),
                            LocalGet(2),
                            call!(COMPONENT, "shouldDebugGraphics", "()I"),
                            call!(DEBUG, "setDebugOptions", "(I)V"),
                        ]);
                    }
                }
            }
            (DEBUG, "create") => {
                locals.push(PAYLOAD);
                let ty = l.allocate(class, DEBUG)?;
                let init = l
                    .construct(class, &method(DEBUG, "<init>", CTOR), ty, ty)?
                    .context("debug copy")?;
                c.extend([l.new_object(ty), LocalTee(next)]);
                draw!();
                c.extend([Call(init), LocalGet(next), cast(class)]);
                get!("debugOptions", "I");
                c.extend([
                    store(class, slot(l, class, m, n, "debugOptions", "I")?),
                    LocalGet(next),
                ]);
            }
            (_, "getDebugOptions" | "getDebugGraphicsOptions") => get!("debugOptions", "I"),
            (_, "setDebugOptions") => {
                c.extend([LocalGet(1), I32Const(-1), I32Eq, If(E)]);
                put!("debugOptions", "I", I32Const(0));
                c.push(Else);
                c.extend([LocalGet(0), cast(class)]);
                get!("debugOptions", "I");
                c.extend([
                    LocalGet(1),
                    I32Or,
                    store(class, slot(l, class, m, n, "debugOptions", "I")?),
                    End,
                ]);
            }
            (_, "isDrawingBuffer" | "isPaintingTile") => c.push(I32Const(0)),
            (_, "dispose") => {
                get!("graphics", G);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                draw!();
                put!("graphics", G, RefNull(NULL_REF));
                c.push(End);
            }
            _ => {
                if !k.starts_with("get") {
                    let concat = call!(STRING, "concat", CONCAT);
                    get!("debugOptions", "I");
                    c.extend([
                        I32Const(1),
                        I32And,
                        If(E),
                        GlobalGet(global!(DEBUG, "logStream", OUTPUT)),
                        lit!("Graphics("),
                    ]);
                    get!("graphicsID", "I");
                    c.extend([value!("I"), concat.clone(), lit!("-"), concat.clone()]);
                    get!("debugOptions", "I");
                    c.extend([
                        value!("I"),
                        concat.clone(),
                        lit!(format!(") {k}")),
                        concat,
                        call!(STREAM, "println", "(Ljava/lang/String;)V"),
                        End,
                    ]);
                }
                if (k.starts_with("draw") || k.starts_with("fill")) && k != "drawImage" {
                    locals.extend([PAYLOAD, I]);
                    get!("debugOptions", "I");
                    c.extend([I32Const(2), I32And, If(E)]);
                    get!("graphics", G);
                    c.extend([
                        call!(GRAPHICS, "getColor", "()Ljava/awt/Color;"),
                        LocalSet(next),
                        Block(E),
                        Loop(E),
                        LocalGet(next + 1),
                        GlobalGet(global!(DEBUG, "flashCount", "I")),
                        I32Const(2),
                        I32Mul,
                        I32Const(1),
                        I32Sub,
                        I32GeS,
                        BrIf(1),
                    ]);
                    get!("graphics", G);
                    c.extend([
                        LocalGet(next),
                        GlobalGet(global!(DEBUG, "flashColor", COLOR)),
                        LocalGet(next + 1),
                        I32Const(1),
                        I32And,
                        TypedSelect(PAYLOAD),
                        call!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
                    ]);
                    draw!();
                    c.extend([
                        GlobalGet(global!(DEBUG, "flashTime", "I")),
                        I64ExtendI32S,
                        Call(l.call(class, &method("java/lang/Thread", "sleep", "(J)V"), false)?),
                        LocalGet(next + 1),
                        I32Const(1),
                        I32Add,
                        LocalSet(next + 1),
                        Br(0),
                        End,
                        End,
                    ]);
                    get!("graphics", G);
                    c.extend([
                        LocalGet(next),
                        call!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
                        End,
                    ]);
                }
                draw!();
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
