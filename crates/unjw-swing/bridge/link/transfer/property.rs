//! PropertyTransferable retains the bean and descriptor. The value is read
//! at paste time and the MIME representation is the declared property type.
use super::*;
use unjw_swing::api::transfer::DATA;
const PD: &str = "java/beans/PropertyDescriptor";
const INFO: &str = "java/beans/BeanInfo";
const METHOD: &str = "java/lang/reflect/Method";
const OBJECT: &str = "java/lang/Object";
const CLASS: &str = "java/lang/Class";
const FLAVOR: &str = "java/awt/datatransfer/DataFlavor";
const STR: &str = "java/lang/String";
const TEXT: &str = "()Ljava/lang/String;";
const TYPE: &str = "()Ljava/lang/Class;";
const ACCESSOR: &str = "()Ljava/lang/reflect/Method;";
const PROPS: &str = "[Ljava/beans/PropertyDescriptor;";
const TYPES: &str = "[Ljava/lang/Class;";
const LIST: &str = "[Ljava/awt/datatransfer/DataFlavor;";
const ARGS: &str = "[Ljava/lang/Object;";
const COMPONENT_TYPE: &str = "Ljavax/swing/JComponent;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    if key != "matchesFlavor" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, TRANSFER | INFO))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! load {
        ($name:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, &m.class, $name, $ty)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! bean {
        () => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(BEAN_ACCESS, "getPropertyDescriptor", BEAN),
                        false,
                    )?
                    .0,
                ),
            ])
        };
    }
    macro_rules! property_type {
        () => {{
            load!("property", DESC);
            c.push(call!(PD, "getPropertyType", TYPE));
        }};
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("property dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    macro_rules! catch {
        ($i:expr,$kind:expr) => {{
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee($i),
                RefTestNonNull(HeapType::Concrete(l.classes.load($kind)?)),
                I32Eqz,
                If(E),
                LocalGet($i),
                Throw(exceptions::TAG),
                End,
            ]);
        }};
    }
    macro_rules! each {
        ($list:expr,$i:expr,$ty:expr) => {
            c.extend([
                Block(E),
                Loop(E),
                LocalGet($i),
                LocalGet($list),
                cast($ty),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet($list),
                cast($ty),
                LocalGet($i),
                ArrayGet($ty),
                LocalGet($i),
                I32Const(1),
                I32Add,
                LocalSet($i),
            ])
        };
    }
    match key {
        "getPropertyDescriptor" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            let props = l.classes.load(PROPS)?;
            let types = l.classes.load(TYPES)?;
            load!("propertyName", STRING);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                Block(E),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(1),
                call!(OBJECT, "getClass", TYPE),
                stat!(
                    "java/beans/Introspector",
                    "getBeanInfo",
                    "(Ljava/lang/Class;)Ljava/beans/BeanInfo;"
                ),
                LocalSet(3),
                Br(2),
            ]);
            catch!(6, "java/beans/IntrospectionException");
            c.extend([
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(3),
                call!(
                    INFO,
                    "getPropertyDescriptors",
                    "()[Ljava/beans/PropertyDescriptor;"
                ),
                LocalSet(3),
            ]);
            each!(3, 5, props);
            c.extend([
                LocalSet(4),
                LocalGet(2),
                LocalGet(4),
                call!("java/beans/FeatureDescriptor", "getName", TEXT),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(4),
                call!(PD, "getReadMethod", ACCESSOR),
                LocalTee(6),
                RefIsNull,
                BrIf(0),
                LocalGet(6),
                call!(METHOD, "getParameterTypes", "()[Ljava/lang/Class;"),
                cast(types),
                ArrayLen,
                BrIf(0),
                LocalGet(4),
                Return,
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getSourceActions" => {
            bean!();
            c.extend([RefIsNull, I32Eqz]);
        }
        "createTransferable" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            bean!();
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            init!(PROPERTY, PROP_INIT, 3, LocalGet(2), LocalGet(1));
            c.push(LocalGet(3));
        }
        "matchesFlavor" => {
            for (name, value) in [
                ("getPrimaryType", "application"),
                ("getSubType", "x-java-jvm-local-objectref"),
            ] {
                c.extend([
                    lit!(value),
                    LocalGet(1),
                    call!(FLAVOR, name, TEXT),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
            }
            // On import the writer has to accept the flavor; on export the flavor
            // has to accept the reader's result.
            c.extend([
                LocalGet(1),
                call!(FLAVOR, "getRepresentationClass", TYPE),
                LocalSet(1),
                LocalGet(2),
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                LocalGet(1),
                call!(CLASS, "isAssignableFrom", "(Ljava/lang/Class;)Z"),
                Else,
                LocalGet(1),
                LocalGet(0),
                call!(CLASS, "isAssignableFrom", "(Ljava/lang/Class;)Z"),
                End,
            ]);
        }
        "importData" | "canImport" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            let types = l.classes.load(TYPES)?;
            let list = l.classes.load(LIST)?;
            c.push(Block(E));
            bean!();
            c.extend([
                LocalTee(3),
                RefIsNull,
                BrIf(0),
                LocalGet(3),
                call!(PD, "getWriteMethod", ACCESSOR),
                LocalTee(3),
                RefIsNull,
                BrIf(0),
                LocalGet(3),
                call!(METHOD, "getParameterTypes", "()[Ljava/lang/Class;"),
                LocalTee(4),
                cast(types),
                ArrayLen,
                I32Const(1),
                I32Ne,
                BrIf(0),
                LocalGet(4),
                cast(types),
                I32Const(0),
                ArrayGet(types),
                LocalSet(4),
                LocalGet(2),
            ]);
            if key == "importData" {
                c.push(call!(TRANSFER, "getTransferDataFlavors", FLAVORS));
            }
            c.push(LocalSet(5));
            nonnull(5, l, &mut c);
            each!(5, 6, list);
            c.extend([
                LocalSet(7),
                LocalGet(4),
                LocalGet(7),
                I32Const(1),
                stat!(HANDLER, "matchesFlavor", MATCH),
                I32Eqz,
                BrIf(0),
            ]);
            locals.push(PAYLOAD);
            if key == "canImport" {
                c.extend([I32Const(1), Return]);
            } else {
                exceptions::open_catch(&mut c);
                c.extend([
                    LocalGet(3),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(7),
                    call!(TRANSFER, "getTransferData", DATA),
                    ArrayNewFixed {
                        array_type_index: l.classes.load(ARGS)?,
                        array_size: 1,
                    },
                    Call({
                        let component = l.classes.load(COMPONENT)?;
                        l.invoke_bean_property_on(class, true, Some(component))?
                    }),
                    Drop,
                    I32Const(1),
                    Return,
                ]);
                catch!(7, "java/lang/Exception");
                c.extend([I32Const(0), Return]);
            }
            c.extend([End, End, End, I32Const(0)]);
        }
        "<init>" => {
            for (i, name, d) in [(1, "property", DESC), (2, "component", COMPONENT_TYPE)] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i),
                    store(class, slot(l, class, m, PROPERTY, name, d)?),
                ]);
            }
        }
        "getTransferDataFlavors" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let list = l.classes.load(LIST)?;
            c.push(lit!("application/x-java-jvm-local-objectref;class="));
            property_type!();
            c.extend([
                call!(CLASS, "getName", TEXT),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalSet(1),
            ]);
            exceptions::open_catch(&mut c);
            init!(FLAVOR, "(Ljava/lang/String;)V", 2, LocalGet(1));
            c.extend([
                LocalGet(2),
                ArrayNewFixed {
                    array_type_index: list,
                    array_size: 1,
                },
                Return,
            ]);
            catch!(2, "java/lang/ClassNotFoundException");
            c.push(ArrayNewFixed {
                array_type_index: list,
                array_size: 0,
            });
        }
        "isDataFlavorSupported" => {
            property_type!();
            c.extend([
                LocalGet(1),
                I32Const(0),
                stat!(HANDLER, "matchesFlavor", MATCH),
            ]);
        }
        "getTransferData" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(PROPERTY, "isDataFlavorSupported", TEST),
                I32Eqz,
                If(E),
            ]);
            init!(
                "java/awt/datatransfer/UnsupportedFlavorException",
                "(Ljava/awt/datatransfer/DataFlavor;)V",
                2,
                LocalGet(1)
            );
            c.extend([LocalGet(2), Throw(exceptions::TAG), End]);
            exceptions::open_catch(&mut c);
            load!("property", DESC);
            c.push(call!(PD, "getReadMethod", ACCESSOR));
            load!("component", COMPONENT_TYPE);
            c.extend([
                ArrayNewFixed {
                    array_type_index: l.classes.load(ARGS)?,
                    array_size: 0,
                },
                Call({
                    let component = l.classes.load(COMPONENT)?;
                    l.invoke_bean_property_on(class, false, Some(component))?
                }),
                Return,
            ]);
            catch!(2, "java/lang/Exception");
            c.push(lit!("Property read failed: "));
            load!("property", DESC);
            c.extend([
                call!("java/beans/FeatureDescriptor", "getName", TEXT),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalSet(2),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IOException),
                LocalGet(2),
                &mut c,
            );
        }
        _ => bail!("unsupported property transfer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
