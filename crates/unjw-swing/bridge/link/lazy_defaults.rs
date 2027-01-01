//! Resolve lazy inputs and proxy constructors at first access, using the
//! application's class loader when supplied through the defaults table.
use super::*;
use crate::wasm::bytecode::boxing::Primitive;
use unjw_swing::api::{
    defaults,
    icon::IMAGE_RESOURCE,
    laf::{DEFAULTS, GET_TEXT, INFO, LAF, UI},
    lazy_defaults as defs,
};
const E: BlockType = BlockType::Empty;
const CLASS: &str = "java/lang/Class";
const STR: &str = "java/lang/String";
const LOADER: &str = "java/lang/ClassLoader";
const LOAD: &str = "(Ljava/lang/String;)Ljava/lang/Class;";
const VECTOR: &str = "java/util/Vector";
const OBJ: &str = "java/lang/Object";
const CLASSES: &str = "[Ljava/lang/Class;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if n != LAF {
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! ctor {
        ($t:expr,$d:expr,$id:expr) => {
            Call(
                l.construct(class, &method($t, "<init>", $d), $id, $id)?
                    .context("lazy defaults constructor")?,
            )
        };
    }
    macro_rules! recover {
        ($i:expr,$ty:expr) => {{
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee($i),
                RefTestNonNull(HeapType::Concrete(l.classes.load($ty)?)),
                I32Eqz,
                If(E),
                LocalGet($i),
                Throw(exceptions::TAG),
                End,
                RefNull(NULL_REF),
            ]);
        }};
    }
    match (n, k) {
        (INFO, "toString") => {
            let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            c.extend([
                LocalGet(0),
                call!(OBJ, "getClass", "()Ljava/lang/Class;"),
                call!(CLASS, "getName", GET_TEXT),
            ]);
            for (sep, getter) in [("[", "getName"), (" ", "getClassName")] {
                c.extend([
                    lit!(sep),
                    concat.clone(),
                    LocalGet(0),
                    call!(INFO, getter, GET_TEXT),
                    stat!(STR, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;"),
                    concat.clone(),
                ]);
            }
            c.extend([lit!("]"), concat]);
        }
        (defs::INPUT, "<init>") => put!("bindings", defs::ARGS, LocalGet(1)),
        (defs::INPUT, "createValue") => {
            get!("bindings", defs::ARGS);
            c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
            get!("bindings", defs::ARGS);
            c.push(stat!(
                LAF,
                "makeInputMap",
                "([Ljava/lang/Object;)Ljavax/swing/InputMap;"
            ));
        }
        (LAF, "makeIcon") => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, defs::ICON)?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                ctor!(defs::ICON, defs::INIT, ty),
                LocalGet(2),
            ]);
        }
        (defs::ICON, "<init>") => {
            put!("base", defs::CLASS, LocalGet(1));
            put!("path", defs::TEXT, LocalGet(2));
        }
        (defs::ICON, "createValue") => {
            locals.extend([PAYLOAD; 3]);
            let icon = l.allocate(class, IMAGE_RESOURCE)?;
            let bytes = l.classes.load("[B")?;
            exceptions::open_catch(&mut c);
            get!("base", defs::CLASS);
            get!("path", defs::TEXT);
            c.extend([
                call!(
                    CLASS,
                    "getResourceAsStream",
                    "(Ljava/lang/String;)Ljava/io/InputStream;"
                ),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            read_resource(l, class, 2, 5, &mut c)?;
            c.extend([
                LocalSet(3),
                LocalGet(3),
                cast(bytes),
                ArrayLen,
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                // ImageIcon.<clinit> creates the Component used by MediaTracker.
                Call(l.initialize(icon)),
                l.new_object(icon),
                LocalTee(4),
                LocalGet(3),
                ctor!(IMAGE_RESOURCE, "([B)V", icon),
                LocalGet(4),
                Return,
            ]);
            recover!(2, "java/io/IOException");
        }
        (defs::PROXY, "<init>") => {
            put!("className", defs::TEXT, LocalGet(1));
            let method_name = d.starts_with("(Ljava/lang/String;Ljava/lang/String;");
            if method_name {
                put!("methodName", defs::TEXT, LocalGet(2));
            }
            if d.ends_with("[Ljava/lang/Object;)V") {
                let i = if method_name { 3 } else { 2 };
                let arr = l.classes.load(defs::ARGS)?;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(i),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(i),
                    cast(arr),
                    ArrayLen,
                    l.new_array(arr),
                    LocalSet(i + 1),
                    LocalGet(i + 1),
                    cast(arr),
                    I32Const(0),
                    LocalGet(i),
                    cast(arr),
                    I32Const(0),
                    LocalGet(i),
                    cast(arr),
                    ArrayLen,
                    W::ArrayCopy {
                        array_type_index_dst: arr,
                        array_type_index_src: arr,
                    },
                ]);
                put!("args", defs::ARGS, LocalGet(i + 1));
                c.push(End);
            }
        }
        (defs::PROXY, "createValue") => {
            // loader, target, arguments, formal types, index, argument, factory name
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ]);
            let array = l.classes.load(defs::ARGS)?;
            let types = l.classes.load(CLASSES)?;
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                lit!("ClassLoader"),
                call!(DEFAULTS, "get", defaults::GET),
                LocalSet(2),
                End,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(LOADER)?)),
                I32Eqz,
                If(E),
                stat!("java/lang/Thread", "currentThread", "()Ljava/lang/Thread;"),
                call!(
                    "java/lang/Thread",
                    "getContextClassLoader",
                    "()Ljava/lang/ClassLoader;"
                ),
                LocalTee(2),
                RefIsNull,
                If(E),
                stat!(LOADER, "getSystemClassLoader", "()Ljava/lang/ClassLoader;"),
                LocalSet(2),
                End,
                End,
            ]);
            get!("className", defs::TEXT);
            c.extend([
                I32Const(1),
                LocalGet(2),
                stat!(
                    CLASS,
                    "forName",
                    "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;"
                ),
                LocalSet(3),
            ]);
            get!("args", defs::ARGS);
            c.extend([
                LocalTee(4),
                RefIsNull,
                If(E),
                I32Const(0),
                l.new_array(array),
                LocalSet(4),
                End,
                LocalGet(4),
                cast(array),
                ArrayLen,
                l.new_array(types),
                LocalSet(5),
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(4),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(4),
                cast(array),
                LocalGet(6),
                ArrayGet(array),
                LocalSet(7),
                LocalGet(5),
                cast(types),
                LocalGet(6),
            ]);
            for (ty, kind) in [
                ("java/lang/Integer", Primitive::Int),
                ("java/lang/Boolean", Primitive::Boolean),
            ] {
                c.extend([
                    LocalGet(7),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                    If(BlockType::Result(PAYLOAD)),
                    Call(l.primitive_mirror(kind).1),
                    Else,
                ]);
            }
            let color = l.classes.load("java/awt/Color")?;
            c.extend([
                LocalGet(7),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("javax/swing/plaf/ColorUIResource")?,
                )),
                If(BlockType::Result(PAYLOAD)),
                Call(l.class_mirror(color).1),
                Else,
                LocalGet(7),
                call!(OBJ, "getClass", "()Ljava/lang/Class;"),
                End,
                End,
                End,
                ArraySet(types),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
            get!("methodName", defs::TEXT);
            c.extend([
                LocalTee(8),
                RefIsNull,
                If(E),
                LocalGet(3),
                LocalGet(5),
                call!(
                    CLASS,
                    "getConstructor",
                    "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;"
                ),
                LocalGet(4),
                call!(
                    "java/lang/reflect/Constructor",
                    "newInstance",
                    "([Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Return,
                End,
                LocalGet(3),
                LocalGet(8),
                LocalGet(5),
                call!(
                    CLASS,
                    "getMethod",
                    "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;"
                ),
                LocalGet(3),
                LocalGet(4),
                call!(
                    "java/lang/reflect/Method",
                    "invoke",
                    "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Return,
            ]);
            recover!(2, "java/lang/Exception");
        }
        (DEFAULTS, "getUIClass") if d != defs::GET_UI_CLASS => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(DEFAULTS, k, defs::GET_UI_CLASS),
            ]);
        }
        (DEFAULTS, "getUIClass") => {
            locals.push(PAYLOAD);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(DEFAULTS, "get", defaults::GET),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(3),
                stat!(CLASS, "forName", LOAD),
                Else,
                LocalGet(2),
                LocalGet(3),
                call!(LOADER, "loadClass", LOAD),
                End,
                LocalSet(3),
            ]);
            let ui = l.classes.load(UI)?;
            c.extend([
                Call(l.class_mirror(ui).1),
                LocalGet(3),
                call!(CLASS, "isAssignableFrom", "(Ljava/lang/Class;)Z"),
                If(E),
                LocalGet(3),
                Return,
                End,
                RefNull(NULL_REF),
                Return,
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/lang/ClassNotFoundException")?,
                )),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/lang/ClassCastException")?,
                )),
                I32Or,
                I32Eqz,
                If(E),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
                RefNull(NULL_REF),
            ]);
        }
        (DEFAULTS, "getUIError") => {
            locals.push(PAYLOAD);
            let err = l.allocate(class, "java/lang/Error")?;
            c.extend([
                l.new_object(err),
                LocalTee(2),
                LocalGet(1),
                ctor!("java/lang/Error", d, err),
                LocalGet(2),
                call!("java/lang/Throwable", "printStackTrace", "()V"),
            ]);
        }
        (DEFAULTS, "keySet") | (defs::KEYS, "iterator") => {
            let ty = if n == DEFAULTS {
                defs::KEYS
            } else {
                defs::ITER
            };
            locals.push(PAYLOAD);
            let id = l.allocate(class, ty)?;
            c.extend([l.new_object(id), LocalTee(1)]);
            if n == DEFAULTS {
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(class, &method("java/util/Hashtable", k, d), false)?
                            .0,
                    ),
                ]);
            } else {
                get!("keys", defs::SET);
            }
            c.extend([ctor!(ty, defs::KEY_INIT, id), LocalGet(1)]);
        }
        (defs::KEYS | defs::ITER, "<init>") => {
            put!("keys", defs::SET, LocalGet(1));
            if n == defs::ITER {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    Call(
                        l.virtual_call(
                            class,
                            &method("java/util/Set", "toArray", "()[Ljava/lang/Object;"),
                            true,
                        )?
                        .0,
                    ),
                    store(class, slot(l, class, m, n, "snapshot", defs::ARGS)?),
                ]);
            }
        }
        (defs::KEYS, _) => {
            get!("keys", defs::SET);
            if d.starts_with("(L") {
                c.push(LocalGet(1));
            }
            c.push(Call(
                l.virtual_call(class, &method("java/util/Set", k, d), true)?
                    .0,
            ));
        }
        (defs::ITER, "next" | "hasNext") => {
            let arr = l.classes.load(defs::ARGS)?;
            get!("index", "I");
            get!("snapshot", defs::ARGS);
            c.extend([cast(arr), ArrayLen, I32LtU]);
            if k == "next" {
                c.extend([I32Eqz, If(E)]);
                throw(Builtin::NoSuchElementException, l, &mut c);
                c.extend([End, LocalGet(0), cast(class)]);
                get!("snapshot", defs::ARGS);
                c.push(cast(arr));
                get!("index", "I");
                c.extend([
                    ArrayGet(arr),
                    store(
                        class,
                        slot(l, class, m, n, "current", "Ljava/lang/Object;")?,
                    ),
                    LocalGet(0),
                    cast(class),
                ]);
                get!("index", "I");
                c.extend([
                    I32Const(1),
                    I32Add,
                    store(class, slot(l, class, m, n, "index", "I")?),
                ]);
                get!("current", "Ljava/lang/Object;");
            }
        }
        (defs::ITER, "remove") => {
            get!("current", "Ljava/lang/Object;");
            c.extend([RefIsNull, If(E)]);
            throw(Builtin::IllegalStateException, l, &mut c);
            c.push(End);
            get!("keys", defs::SET);
            get!("current", "Ljava/lang/Object;");
            c.extend([
                Call(
                    l.virtual_call(
                        class,
                        &method("java/util/Set", "remove", "(Ljava/lang/Object;)Z"),
                        true,
                    )?
                    .0,
                ),
                Drop,
            ]);
            put!("current", "Ljava/lang/Object;", RefNull(NULL_REF));
        }
        (DEFAULTS, "addResourceBundle" | "addInternalBundle" | "removeResourceBundle") => {
            put!("resourceCache", "Ljava/util/HashMap;", RefNull(NULL_REF));
            locals.push(PAYLOAD);
            c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
            get!("resourceBundles", defs::BUNDLES);
            c.extend([LocalTee(2), RefIsNull, If(E)]);
            if k != "removeResourceBundle" {
                let ty = l.allocate(class, VECTOR)?;
                c.extend([l.new_object(ty), LocalTee(2), ctor!(VECTOR, "()V", ty)]);
                put!("resourceBundles", defs::BUNDLES, LocalGet(2));
                c.extend([
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    call!(VECTOR, "contains", "(Ljava/lang/Object;)Z"),
                    If(E),
                    Return,
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                ]);
            } else {
                c.extend([
                    Return,
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    call!(VECTOR, "removeElement", "(Ljava/lang/Object;)Z"),
                    Drop,
                ]);
            }
        }
        (DEFAULTS, "lookupBundle" | "resourceValues") => {
            return super::bundle_aliases::bind(l, class, m);
        }
        _ => bail!("unexpected UI defaults method {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

/// Stream both icons and audio resources through the Java 8 InputStream API.
/// The first two scratch locals hold the output stream and the byte buffer.
pub(super) fn read_resource<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    stream: u32,
    temp: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    const OUT: &str = "java/io/ByteArrayOutputStream";
    const INPUT: &str = "java/io/InputStream";
    let bytes = l.classes.load("[B")?;
    let id = l.allocate(class, OUT)?;
    let init = l
        .construct(class, &method(OUT, "<init>", "()V"), id, id)?
        .context("UI resource buffer")?;
    let read = l
        .virtual_call(class, &method(INPUT, "read", "([B)I"), false)?
        .0;
    let write = l
        .virtual_call(class, &method(OUT, "write", "([BII)V"), false)?
        .0;
    let finish = l
        .virtual_call(class, &method(OUT, "toByteArray", "()[B"), false)?
        .0;
    let close = l
        .virtual_call(class, &method(INPUT, "close", "()V"), false)?
        .0;
    c.extend([
        l.new_object(id),
        LocalTee(temp),
        Call(init),
        I32Const(4096),
        l.new_array(bytes),
        LocalSet(temp + 1),
        Block(E),
        Loop(E),
        LocalGet(stream),
        LocalGet(temp + 1),
        Call(read),
        LocalTee(temp + 2),
        I32Const(0),
        I32LtS,
        BrIf(1),
        LocalGet(temp),
        LocalGet(temp + 1),
        I32Const(0),
        LocalGet(temp + 2),
        Call(write),
        Br(0),
        End,
        End,
        LocalGet(stream),
        Call(close),
        LocalGet(temp),
        Call(finish),
    ]);
    Ok(())
}
