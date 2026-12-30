//! Bind registered parameter converters once per application, before listen.
use super::*;

pub(in crate::wasm::bytecode::rest) const PROVIDER: &str =
    "jakarta/ws/rs/ext/ParamConverterProvider";
const CONVERTER: &str = "jakarta/ws/rs/ext/ParamConverter";
const PARAM: &str = "java/lang/reflect/Parameter";
const FROM: &str = "(Ljava/lang/String;)Ljava/lang/Object;";

pub(super) fn enabled<R: Read + Seek>(l: &mut Linker<R>) -> bool {
    l.classes.may_supply_spi(PROVIDER) && !contracts::candidates(PROVIDER, l).is_empty()
}

// The binding plan contains a type and then Path, Query, Header, Default
// and optionally Form, Matrix, Cookie and Encoded. Only replace the type after a provider accepts it.
pub(super) fn prepare<R: Read + Seek>(
    id: u32,
    first: i32,
    width: i32,
    inject: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let offset = |i| {
        [
            LocalGet(20),
            cast(objects),
            LocalGet(21),
            I32Const(width),
            I32Mul,
            I32Const(first + i),
            I32Add,
        ]
    };
    c.extend([Block(E), LocalGet(32), RefIsNull, BrIf(0)]);
    for i in [1, 2, 3, 5, 6, 7].into_iter().filter(|&i| i < width) {
        c.extend(offset(i));
        c.extend([ArrayGet(objects), RefIsNull]);
        if i > 1 {
            c.push(I32And);
        }
    }
    c.push(BrIf(0));
    c.extend(offset(4));
    c.extend([ArrayGet(objects), LocalSet(42)]);
    select(
        id,
        32,
        19,
        42,
        37,
        if inject {
            Site::Element
        } else {
            Site::Parameter
        },
        l,
        c,
    )?;
    c.extend(offset(0));
    c.push(lit("@Converted ", l));
    c.extend(offset(0));
    c.extend([
        ArrayGet(objects),
        v(
            STRING,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?,
        ArraySet(objects),
    ]);
    c.extend([
        LocalGet(36),
        cast(objects),
        LocalGet(21),
        LocalGet(38),
        ArraySet(objects),
        End,
    ]);
    Ok(())
}

#[derive(Clone, Copy)]
enum Site {
    Element,
    Parameter,
    Field,
    Setter,
}

// Both transports enter with a block for "no matching converter".
// On success the selected plan occupies scratch + 1.
fn select<R: Read + Seek>(
    id: u32,
    providers: u32,
    parameter: u32,
    default: u32,
    scratch: u32,
    site: Site,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let [iter, converter, raw, generic, annotations] = std::array::from_fn(|i| scratch + i as u32);
    const FIELD: &str = "java/lang/reflect/Field";
    const LOOKUP: &str = "(Ljava/lang/Class;Ljava/lang/reflect/Type;[Ljava/lang/annotation/Annotation;)Ljakarta/ws/rs/ext/ParamConverter;";
    let (annotation_source, annotated_type) = if matches!(site, Site::Element) {
        c.extend([LocalGet(45), LocalSet(raw), LocalGet(46), LocalSet(generic)]);
        (parameter, injection::ELEMENT)
    } else {
        let (owner, getter, annotation_source, annotated_type) = match site {
            Site::Element => unreachable!(),
            Site::Field => {
                c.extend([
                    LocalGet(parameter),
                    v(FIELD, "getType", "()Ljava/lang/Class;", l)?,
                ]);
                (FIELD, "getGenericType", parameter, FIELD)
            }
            Site::Parameter | Site::Setter => {
                field(
                    l.builtin_instance(Builtin::ReflectParameter),
                    crate::wasm::bytecode::reflection::parameters::TYPE,
                    parameter,
                    c,
                );
                if matches!(site, Site::Setter) {
                    // Setter annotations are on the method, not its argument.
                    (PARAM, "getParameterizedType", 0, METHOD)
                } else {
                    (PARAM, "getParameterizedType", parameter, PARAM)
                }
            }
        };
        c.extend([
            LocalSet(raw),
            LocalGet(parameter),
            v(owner, getter, "()Ljava/lang/reflect/Type;", l)?,
            LocalSet(generic),
        ]);
        (annotation_source, annotated_type)
    };
    // Repeated query/header values use a converter for the element.
    for (i, interface) in ["java/util/List", "java/util/Set", "java/util/SortedSet"]
        .iter()
        .enumerate()
    {
        let class = l.classes.load_builtin(builtin(interface));
        c.extend([LocalGet(raw), Call(l.class_mirror(class).1), RefEq]);
        if i != 0 {
            c.push(I32Or);
        }
    }
    let parameterized = "java/lang/reflect/ParameterizedType";
    let type_id = l.classes.load_builtin(builtin(parameterized));
    let types = l.classes.load("[Ljava/lang/reflect/Type;")?;
    c.extend([If(E), LocalGet(generic)]);
    l.type_test(type_id, c);
    c.extend([
        I32Eqz,
        BrIf(1),
        LocalGet(generic),
        v(
            parameterized,
            "getActualTypeArguments",
            "()[Ljava/lang/reflect/Type;",
            l,
        )?,
        LocalTee(iter),
        cast(types),
        ArrayLen,
        I32Const(1),
        I32Ne,
        BrIf(1),
        LocalGet(iter),
        cast(types),
        I32Const(0),
        ArrayGet(types),
        LocalTee(generic),
    ]);
    let class = l.classes.load_builtin(Builtin::Class);
    l.type_test(class, c);
    c.extend([
        I32Eqz,
        BrIf(1),
        LocalGet(generic),
        LocalSet(raw),
        End,
        LocalGet(annotation_source),
        v(
            annotated_type,
            "getAnnotations",
            "()[Ljava/lang/annotation/Annotation;",
            l,
        )?,
        LocalSet(annotations),
        LocalGet(providers),
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(iter),
        Loop(E),
        LocalGet(iter),
        v("java/util/Iterator", "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(iter),
        v("java/util/Iterator", "next", OBJ, l)?,
        LocalGet(raw),
        LocalGet(generic),
        LocalGet(annotations),
        v(PROVIDER, "getConverter", LOOKUP, l)?,
        LocalTee(converter),
        RefIsNull,
        BrIf(0),
        End,
        NULL,
        LocalSet(generic),
        LocalGet(default),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(converter),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalSet(raw),
    ]);
    annotation(raw, CLASS, "jakarta/ws/rs/ext/ParamConverter$Lazy", l, c)?;
    c.extend([
        RefIsNull,
        If(E),
        LocalGet(converter),
        LocalGet(default),
        v(CONVERTER, "fromString", FROM, l)?,
        LocalSet(generic),
        NULL,
        LocalSet(default),
        End,
        Else,
    ]);
    // With no @DefaultValue, an absent primitive is Java's zero value.
    // Do not pass a synthetic "0" through the application's converter.
    use crate::wasm::bytecode::boxing::Primitive;
    for ty in Primitive::VALUES {
        let zero = match ty {
            Primitive::Long => I64Const(0),
            Primitive::Float => F32Const(0.0f32.into()),
            Primitive::Double => F64Const(0.0f64.into()),
            _ => I32Const(0),
        };
        c.extend([
            LocalGet(raw),
            Call(l.primitive_mirror(ty).1),
            RefEq,
            If(E),
            zero,
            Call(static_call(
                id,
                Builtin::Wrapper(ty),
                "valueOf",
                &ty.factory_descriptor(),
                l,
            )?),
            LocalSet(generic),
            End,
        ]);
    }
    c.extend([
        End,
        // [converter, lazy default string, eagerly converted default]
        LocalGet(converter),
        LocalGet(default),
        LocalGet(generic),
        ArrayNewFixed {
            array_type_index: objects,
            array_size: 3,
        },
        LocalSet(converter),
    ]);
    Ok(())
}

fn apply<R: Read + Seek>(plan: u32, value: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        LocalGet(value),
        RefIsNull,
        If(E),
        LocalGet(plan),
        cast(objects),
        I32Const(1),
        ArrayGet(objects),
        LocalSet(value),
        End,
        LocalGet(value),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(plan),
        cast(objects),
        I32Const(2),
        ArrayGet(objects),
        Else,
        LocalGet(plan),
        cast(objects),
        I32Const(0),
        ArrayGet(objects),
        LocalGet(value),
        v(CONVERTER, "fromString", FROM, l)?,
        End,
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn servlet_converter<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if name == "convertRestParameter" {
        apply(0, 1, l, c)?;
        return Ok(vec![]);
    }
    use crate::wasm::bytecode::rest::client::provider::SETTINGS;
    let params = l.classes.load("[Ljava/lang/reflect/Parameter;")?;
    c.extend([
        I32Const(part::providers::servlet_kind(2, l)),
        Call(static_call(
            id,
            builtin(SETTINGS),
            "partProviders",
            part::providers::FACTORY,
            l,
        )?),
        LocalSet(4),
        LocalGet(0),
    ]);
    let site = match name {
        "prepareRestField" => Site::Field,
        "prepareRestSetter" => Site::Setter,
        _ => Site::Parameter,
    };
    if !matches!(site, Site::Field) {
        let owner = if name == "prepareRestConstructor" {
            "java/lang/reflect/Constructor"
        } else {
            METHOD
        };
        c.extend([
            v(
                owner,
                "getParameters",
                "()[Ljava/lang/reflect/Parameter;",
                l,
            )?,
            cast(params),
            LocalGet(1),
            ArrayGet(params),
        ]);
    }
    c.extend([LocalSet(5), Block(E)]);
    select(id, 4, 5, 2, 6, site, l, c)?;
    c.extend([LocalGet(7), Return, End, LocalGet(3), If(E)]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.extend([End, NULL]);
    Ok(vec![PAYLOAD; 7])
}

pub(super) fn convert<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let chars = l.classes.load("[C")?;
    // A null following a collection element is the end marker. Never
    // turn it into a second default value or restart the collection loop.
    c.extend([
        LocalGet(9),
        I32Const(18),
        I32Eq,
        LocalGet(10),
        RefIsNull,
        I32Eqz,
        LocalGet(12),
        RefIsNull,
        I32Or,
        I32And,
        If(E),
    ]);
    field(id, 9, 0, c);
    c.extend([
        LocalGet(2),
        v(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?,
        cast(objects),
        LocalGet(8),
        ArrayGet(objects),
        LocalSet(18),
        LocalGet(10),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(10),
        cast(chars),
        StructNew(l.runtime_string()),
        LocalSet(10),
        End,
    ]);
    apply(18, 10, l, c)?;
    c.extend([
        LocalSet(10),
        // Already materialized. Skip the string and primitive parsers.
        I32Const(1),
        LocalSet(9),
        End,
    ]);
    Ok(())
}
