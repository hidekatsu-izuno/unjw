//! Progress dialogs require an AWT peer. In headless mode a popup attempt
//! raises HeadlessException at the same decision point as the local Swing UI.
use super::*;
use unjw_swing::api::progress::{
    ACCESS, CONTEXT, CT, FILTER, INIT, INPUT, MON_TYPE, MONITOR, PROPERTIES, STREAM,
};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, &m.class, $key, $ty)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,&m.class,$key,$ty)?)])}}
    macro_rules! call {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $sig), false)?
                    .0,
            )
        };
    }
    macro_rules! now {
        () => {
            Call(l.call(
                class,
                &method("java/lang/System", "currentTimeMillis", "()J"),
                false,
            )?)
        };
    }
    if m.class == MONITOR {
        match k {
            "<init>" => {
                put!("min", "I", LocalGet(4));
                put!("max", "I", LocalGet(5));
                put!("note", "Ljava/lang/String;", LocalGet(3));
                put!("millisToDecideToPopup", "I", I32Const(500));
                put!("millisToPopup", "I", I32Const(2000));
                put!("T0", "J", now!());
            }
            "setProgress" => {
                c.push(LocalGet(1));
                get!("max", "I");
                c.extend([
                    I32GeS,
                    If(EMPTY),
                    LocalGet(0),
                    call!(MONITOR, "close", "()V"),
                    Return,
                    End,
                    LocalGet(1),
                    now!(),
                ]);
                get!("T0", "J");
                c.extend([I64Sub, I32WrapI64]);
                for key in ["min", "max", "millisToDecideToPopup", "millisToPopup"] {
                    get!(key, "I");
                }
                c.extend([Call(l.import(Import::SwingProgressPopup)), If(EMPTY)]);
                throw(
                    Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                    l,
                    &mut c,
                );
                c.push(End);
            }
            // No dialog or cancel button is created in the headless toolkit.
            "close" => {}
            "isCanceled" => c.push(I32Const(0)),
            "getAccessibleContext" => {
                locals.push(PAYLOAD);
                get!("accessibleContext", CT);
                let ty = l.allocate(class, ACCESS)?;
                let init = l
                    .construct(
                        class,
                        &method(ACCESS, "<init>", "(Ljavax/swing/ProgressMonitor;)V"),
                        ty,
                        ty,
                    )?
                    .context("accessible progress monitor")?;
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(ty),
                    LocalTee(1),
                    LocalGet(0),
                    Call(init),
                ]);
                put!("accessibleContext", CT, LocalGet(1));
                c.extend([End, LocalGet(1)]);
            }
            _ => {
                let (_, key, ty) = PROPERTIES
                    .into_iter()
                    .find(|(p, _, _)| k.get(3..) == Some(*p))
                    .context("progress property")?;
                if k.starts_with("get") {
                    get!(key, ty);
                } else {
                    put!(key, ty, LocalGet(1));
                }
            }
        }
    } else if m.class == ACCESS {
        match k {
            "<init>" => {
                let base = l.classes.load(CONTEXT)?;
                let init = l
                    .construct(class, &method(CONTEXT, "<init>", "()V"), base, class)?
                    .context("accessible context")?;
                c.extend([LocalGet(0), Call(init)]);
                put!("this$0", MON_TYPE, LocalGet(1));
            }
            "getAccessibleName" | "getAccessibleDescription" => c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(CONTEXT, k, d), false)?.0),
            ]),
            "getAccessibleRole" => {
                let owner = "javax/accessibility/AccessibleRole";
                let id = l.classes.load(owner)?;
                let index = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: owner.into(),
                            name: "PROGRESS_MONITOR".into(),
                            descriptor: format!("L{owner};"),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.extend([Call(l.initialize(id)), GlobalGet(index)]);
            }
            "stateChanged" => {}
            "propertyChange" => nonnull(1, l, &mut c),
            "getAccessibleChildrenCount" => c.push(I32Const(0)),
            _ if d.ends_with(")I") => c.push(I32Const(-1)),
            _ => c.push(RefNull(NULL_REF)),
        }
    } else {
        stream(l, class, m, &mut locals, &mut c)?;
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn stream<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    locals: &mut Vec<ValType>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = l.signature(d)?.params.len() as u32 + 1;
    macro_rules! call {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $sig), false)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, STREAM, $key, $ty)?, 0, c)
        };
    }
    macro_rules! input {
        () => {
            field(
                class,
                read_slot(l, class, m, FILTER, "in", "Ljava/io/InputStream;")?,
                0,
                c,
            )
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,STREAM,$key,$ty)?)])}}
    macro_rules! update {
        () => {{
            get!("monitor", MON_TYPE);
            get!("nread", "I");
            c.push(call!(MONITOR, "setProgress", "(I)V"));
        }};
    }
    match k {
        "<init>" => {
            locals.extend([ValType::I32, PAYLOAD]);
            let base = l.classes.load(FILTER)?;
            let init = l
                .construct(
                    class,
                    &method(FILTER, "<init>", "(Ljava/io/InputStream;)V"),
                    base,
                    class,
                )?
                .context("filter stream")?;
            c.extend([LocalGet(0), LocalGet(3), Call(init)]);
            put!("parentComponent", "Ljava/awt/Component;", LocalGet(1));
            put!("message", "Ljava/lang/Object;", LocalGet(2));
            // Unknown size on IOException. Unrelated exceptions propagate.
            c.extend([
                Block(EMPTY),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    EMPTY,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(3),
                call!(INPUT, "available", "()I"),
                LocalSet(next),
                Br(2),
                End,
                Unreachable,
                End,
                LocalTee(next + 1),
            ]);
            let io = l.classes.load("java/io/IOException")?;
            l.type_test(io, c);
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(next + 1),
                Throw(exceptions::TAG),
                End,
                End,
                LocalGet(0),
                LocalGet(next),
                call!(STREAM, "replaceMonitor", "(I)V"),
            ]);
        }
        "replaceMonitor" => {
            locals.push(PAYLOAD);
            put!("size", "I", LocalGet(1));
            put!("nread", "I", I32Const(0));
            get!("monitor", MON_TYPE);
            c.extend([
                LocalTee(next),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(next),
                call!(MONITOR, "close", "()V"),
                End,
            ]);
            let ty = l.allocate(class, MONITOR)?;
            let init = l
                .construct(class, &method(MONITOR, "<init>", INIT), ty, ty)?
                .context("progress monitor")?;
            c.extend([l.new_object(ty), LocalTee(next)]);
            get!("parentComponent", "Ljava/awt/Component;");
            get!("message", "Ljava/lang/Object;");
            c.extend([RefNull(NULL_REF), I32Const(0), LocalGet(1), Call(init)]);
            put!("monitor", MON_TYPE, LocalGet(next));
        }
        "getProgressMonitor" => get!("monitor", MON_TYPE),
        "close" => {
            input!();
            c.push(call!(INPUT, k, d));
            get!("monitor", MON_TYPE);
            c.push(call!(MONITOR, k, d));
        }
        "reset" => {
            input!();
            c.push(call!(INPUT, k, d));
            c.extend([LocalGet(0), cast(class)]);
            get!("size", "I");
            input!();
            c.extend([
                call!(INPUT, "available", "()I"),
                I32Sub,
                store(class, slot(l, class, m, STREAM, "nread", "I")?),
            ]);
            update!();
        }
        "read" | "skip" => {
            let skip = k == "skip";
            let byte = d == "()I";
            locals.extend([
                if skip { ValType::I64 } else { ValType::I32 },
                ValType::I32,
                PAYLOAD,
            ]);
            input!();
            c.extend((1..next).map(LocalGet));
            c.extend([call!(INPUT, k, d), LocalTee(next)]);
            if skip {
                c.extend([I64Const(0), I64GtS]);
            } else {
                c.extend([I32Const(0), if byte { I32GeS } else { I32GtS }]);
            }
            c.push(If(EMPTY));
            get!("nread", "I");
            c.push(if byte { I32Const(1) } else { LocalGet(next) });
            if skip {
                c.push(I32WrapI64);
            }
            c.extend([I32Add, LocalSet(next + 1)]);
            if !byte {
                c.push(LocalGet(next + 1));
                get!("nread", "I");
                c.extend([I32GtS, If(EMPTY)]);
            }
            put!("nread", "I", LocalGet(next + 1));
            update!();
            if !byte {
                c.push(Else);
                if skip {
                    get!("monitor", MON_TYPE);
                    get!("monitor", MON_TYPE);
                    c.extend([
                        call!(MONITOR, "getMaximum", "()I"),
                        call!(MONITOR, "setProgress", "(I)V"),
                    ]);
                } else {
                    c.push(LocalGet(0));
                    input!();
                    c.extend([
                        call!(INPUT, "available", "()I"),
                        call!(STREAM, "replaceMonitor", "(I)V"),
                    ]);
                }
                c.push(End);
            }
            c.push(End);
            if !skip {
                get!("monitor", MON_TYPE);
                let ex = "java/io/InterruptedIOException";
                let ty = l.allocate(class, ex)?;
                let init = l
                    .construct(
                        class,
                        &method(ex, "<init>", "(Ljava/lang/String;)V"),
                        ty,
                        ty,
                    )?
                    .context("progress interruption")?;
                c.extend([
                    call!(MONITOR, "isCanceled", "()Z"),
                    If(EMPTY),
                    l.new_object(ty),
                    LocalTee(next + 2),
                    Call(
                        l.string_literal(&"progress".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    Call(init),
                    LocalGet(next + 2),
                    cast(ty),
                ]);
                get!("nread", "I");
                c.extend([
                    store(ty, slot(l, class, m, ex, "bytesTransferred", "I")?),
                    LocalGet(next + 2),
                    Throw(exceptions::TAG),
                    End,
                ]);
            }
            c.push(LocalGet(next));
        }
        _ => bail!("unknown progress input operation {m:?}"),
    }
    Ok(())
}
