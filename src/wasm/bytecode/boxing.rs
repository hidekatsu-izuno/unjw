pub(super) mod bits;
mod decode;
pub(super) mod extra;
pub(super) mod exact;
mod property;
mod sequence_parse;
pub(super) mod unsigned;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::MethodRef;
use crate::wasm::archive_runtime::Import;

use super::{
    Body, Value,
    exceptions::{Builtin, PAYLOAD},
    link::{Linker, narrow},
};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) enum Primitive {
    Boolean,
    Byte,
    Short,
    Char,
    Int,
    Long,
    Float,
    Double,
    Void,
}

impl Primitive {
    pub const VALUES: [Self; 8] = [
        Self::Boolean,
        Self::Byte,
        Self::Short,
        Self::Char,
        Self::Int,
        Self::Long,
        Self::Float,
        Self::Double,
    ];

    pub fn of(descriptor: u8) -> Option<Self> {
        Self::VALUES
            .into_iter()
            .find(|ty| ty.descriptor().as_bytes()[0] == descriptor)
            .or_else(|| (descriptor == b'V').then_some(Self::Void))
    }

    pub fn by_wrapper(name: &str) -> Option<Self> {
        Self::VALUES
            .into_iter()
            .chain([Self::Void])
            .find(|ty| ty.wrapper() == name)
    }

    pub fn descriptor(self) -> &'static str {
        match self {
            Self::Boolean => "Z",
            Self::Byte => "B",
            Self::Short => "S",
            Self::Char => "C",
            Self::Int => "I",
            Self::Long => "J",
            Self::Float => "F",
            Self::Double => "D",
            Self::Void => "V",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
            Self::Byte => "byte",
            Self::Short => "short",
            Self::Char => "char",
            Self::Int => "int",
            Self::Long => "long",
            Self::Float => "float",
            Self::Double => "double",
            Self::Void => "void",
        }
    }

    pub fn wrapper(self) -> &'static str {
        match self {
            Self::Boolean => "java/lang/Boolean",
            Self::Byte => "java/lang/Byte",
            Self::Short => "java/lang/Short",
            Self::Char => "java/lang/Character",
            Self::Int => "java/lang/Integer",
            Self::Long => "java/lang/Long",
            Self::Float => "java/lang/Float",
            Self::Double => "java/lang/Double",
            Self::Void => "java/lang/Void",
        }
    }

    pub fn mirror_id(self) -> i32 {
        -1 - self as i32
    }

    pub fn value(self) -> Option<Value> {
        match self {
            Self::Void => None,
            Self::Long => Some(Value::Long),
            Self::Float => Some(Value::Float),
            Self::Double => Some(Value::Double),
            _ => Some(Value::Int),
        }
    }

    pub fn number(self) -> bool {
        !matches!(self, Self::Boolean | Self::Char | Self::Void)
    }

    pub fn widens_to(self, target: Self) -> bool {
        if self == target {
            return true;
        }
        match self {
            Self::Byte => target.number(),
            Self::Short | Self::Char => {
                matches!(target, Self::Int | Self::Long | Self::Float | Self::Double)
            }
            Self::Int => matches!(target, Self::Long | Self::Float | Self::Double),
            Self::Long => matches!(target, Self::Float | Self::Double),
            Self::Float => target == Self::Double,
            _ => false,
        }
    }

    pub fn convert(self, target: Self, code: &mut Vec<W<'static>>) {
        use Value::{Double, Float, Int, Long};
        let source = self.value().unwrap();
        let to = target.value().unwrap();
        if source != to {
            code.push(match (source, to) {
                (Int, Long) => W::I64ExtendI32S,
                (Int, Float) => W::F32ConvertI32S,
                (Int, Double) => W::F64ConvertI32S,
                (Long, Int) => W::I32WrapI64,
                (Long, Float) => W::F32ConvertI64S,
                (Long, Double) => W::F64ConvertI64S,
                (Float, Int) => W::I32TruncSatF32S,
                (Float, Long) => W::I64TruncSatF32S,
                (Float, Double) => W::F64PromoteF32,
                (Double, Int) => W::I32TruncSatF64S,
                (Double, Long) => W::I64TruncSatF64S,
                (Double, Float) => W::F32DemoteF64,
                _ => unreachable!("primitive wrapper conversion"),
            });
        }
        code.extend(narrow(target.descriptor()));
    }

    pub fn constant_resolution(self) -> Option<&'static str> {
        Some(match self {
            Self::Int => "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Integer;",
            Self::Long => "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Long;",
            Self::Float => "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Float;",
            Self::Double => "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Double;",
            _ => return None,
        })
    }

    pub fn factory_descriptor(self) -> String {
        format!("({})L{};", self.descriptor(), self.wrapper())
    }

    fn cache(self) -> Option<(i32, i32)> {
        match self {
            Self::Boolean => Some((0, 2)),
            Self::Char => Some((0, 128)),
            Self::Byte | Self::Short | Self::Int | Self::Long => Some((-128, 256)),
            _ => None,
        }
    }
}

pub(super) enum Method {
    Extra(extra::Method),
    Constructor(Primitive),
    Factory(Primitive),
    Value {
        source: Primitive,
        target: Primitive,
    },
    NumberValue,
    DescribeConstable,
    ResolveConstant(bool),
    NumberNarrow(Primitive),
    ParseBoolean {
        boxed: bool,
    },
    Property(property::Method),
    ParseInteger {
        wide: bool,
        explicit_radix: bool,
        unsigned: bool,
    },
    ParseNarrow(Primitive, bool),
    StringConstructor(Primitive),
    ParseSequence(bool),
    ParseFloating(Primitive),
    BoxParsed {
        primitive: Primitive,
        explicit_radix: bool,
    },
    Decode(Primitive),
    FloatingBits(Primitive, FloatingBits),
    Classify(Primitive, FloatingClass, bool),
    Bits(bits::Operation, bool),
    ToString(Primitive, bool),
    HexString(bool),
    RadixString {
        wide: bool,
        unsigned: bool,
        radix: Option<i32>,
    },
    Equals(Primitive),
    Hash(Primitive),
    PrimitiveHash(Primitive),
    CompareTo(Primitive, bool),
    Compare(Primitive),
    Unsigned(unsigned::Method),
    Signum(bool),
    Arithmetic(Primitive, Arithmetic),
}

#[derive(Clone, Copy)]
pub(super) enum Arithmetic {
    Sum,
    Min,
    Max,
}

impl Arithmetic {
    const METHODS: [(Self, &'static str); 3] =
        [(Self::Sum, "sum"), (Self::Min, "min"), (Self::Max, "max")];

    fn descriptor(primitive: Primitive) -> Option<&'static str> {
        match primitive {
            Primitive::Int => Some("(II)I"),
            Primitive::Long => Some("(JJ)J"),
            Primitive::Float => Some("(FF)F"),
            Primitive::Double => Some("(DD)D"),
            _ => None,
        }
    }

    fn find(primitive: Primitive, name: &str, descriptor: &str) -> Option<Self> {
        if Self::descriptor(primitive)? != descriptor {
            return None;
        }
        Self::METHODS
            .into_iter()
            .find_map(|(operation, candidate)| (candidate == name).then_some(operation))
    }

    pub fn signatures(primitive: Primitive) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::descriptor(primitive)
            .into_iter()
            .flat_map(|descriptor| {
                Self::METHODS
                    .into_iter()
                    .map(move |(_, name)| (name, descriptor))
            })
    }

    fn emit(self, primitive: Primitive, code: &mut Vec<W<'static>>) {
        match self {
            Self::Sum => code.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                match primitive {
                    Primitive::Int => W::I32Add,
                    Primitive::Long => W::I64Add,
                    Primitive::Float => W::F32Add,
                    Primitive::Double => W::F64Add,
                    _ => unreachable!("wrapper sum type"),
                },
            ]),
            Self::Min => min_max(primitive, true, code),
            Self::Max => min_max(primitive, false, code),
        }
    }
}

pub(super) fn min_max(primitive: Primitive, min: bool, code: &mut Vec<W<'static>>) {
    if matches!(primitive, Primitive::Int | Primitive::Long) {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(0),
            W::LocalGet(1),
            match (primitive, min) {
                (Primitive::Int, true) => W::I32LtS,
                (Primitive::Int, false) => W::I32GtS,
                (Primitive::Long, true) => W::I64LtS,
                _ => W::I64GtS,
            },
            W::Select,
        ]);
        return;
    }
    let (ty, ne, compare) = match primitive {
        Primitive::Float => (
            ValType::F32,
            W::F32Ne,
            if min { W::F32Min } else { W::F32Max },
        ),
        Primitive::Double => (
            ValType::F64,
            W::F64Ne,
            if min { W::F64Min } else { W::F64Max },
        ),
        _ => unreachable!("numeric minimum and maximum type"),
    };
    // Return the first NaN operand unchanged. Wasm min/max handle signed zeros.
    code.extend([
        W::LocalGet(0),
        W::LocalGet(0),
        ne.clone(),
        W::If(BlockType::Result(ty)),
        W::LocalGet(0),
        W::Else,
        W::LocalGet(1),
        W::LocalGet(1),
        ne,
        W::If(BlockType::Result(ty)),
        W::LocalGet(1),
        W::Else,
        W::LocalGet(0),
        W::LocalGet(1),
        compare,
        W::End,
        W::End,
    ]);
}

#[derive(Clone, Copy)]
pub(super) enum FloatingBits {
    Raw,
    Canonical,
    Value,
}

#[derive(Clone, Copy)]
pub(super) enum FloatingClass {
    Nan,
    Infinite,
    Finite,
}

impl Method {
    pub fn find(class: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        let target = match (name, descriptor) {
            ("booleanValue", "()Z") => Some(Primitive::Boolean),
            ("byteValue", "()B") => Some(Primitive::Byte),
            ("shortValue", "()S") => Some(Primitive::Short),
            ("charValue", "()C") => Some(Primitive::Char),
            ("intValue", "()I") => Some(Primitive::Int),
            ("longValue", "()J") => Some(Primitive::Long),
            ("floatValue", "()F") => Some(Primitive::Float),
            ("doubleValue", "()D") => Some(Primitive::Double),
            _ => None,
        };
        if class == Builtin::Number {
            return match target {
                Some(target @ (Primitive::Byte | Primitive::Short)) => {
                    Some(Self::NumberNarrow(target))
                }
                Some(target) if target.number() => Some(Self::NumberValue),
                _ => None,
            };
        }
        let Builtin::Wrapper(source) = class else {
            return None;
        };
        source.value()?;
        if let Some(extra) = extra::Method::operation(source, name, descriptor) {
            return Some(Self::Extra(extra));
        }
        if let Some(typed) = source.constant_resolution() {
            match (name, descriptor) {
                ("describeConstable", "()Ljava/util/Optional;") => {
                    return Some(Self::DescribeConstable);
                }
                (
                    "resolveConstantDesc",
                    "(Ljava/lang/invoke/MethodHandles$Lookup;)Ljava/lang/Object;",
                ) => return Some(Self::ResolveConstant(true)),
                ("resolveConstantDesc", signature) if signature == typed => {
                    return Some(Self::ResolveConstant(false));
                }
                _ => {}
            }
        }
        if let Some(method) = property::Method::find(source, name, descriptor) {
            return Some(Self::Property(method));
        }
        if let Some(method) = unsigned::Method::operation(source, name, descriptor) {
            return Some(Self::Unsigned(method));
        }
        if let Some((operation, wide)) = bits::Operation::find(source, name, descriptor) {
            return Some(Self::Bits(operation, wide));
        }
        if let Some(operation) = Arithmetic::find(source, name, descriptor) {
            return Some(Self::Arithmetic(source, operation));
        }
        match (source, name, descriptor) {
            (Primitive::Boolean, "parseBoolean", "(Ljava/lang/String;)Z") => {
                return Some(Self::ParseBoolean { boxed: false });
            }
            (Primitive::Boolean, "valueOf", "(Ljava/lang/String;)Ljava/lang/Boolean;") => {
                return Some(Self::ParseBoolean { boxed: true });
            }
            (Primitive::Int, "parseInt", sequence_parse::INT)
            | (Primitive::Long, "parseLong", sequence_parse::LONG) => {
                return Some(Self::ParseSequence(source == Primitive::Long));
            }
            (Primitive::Byte, "parseByte", "(Ljava/lang/String;)B" | "(Ljava/lang/String;I)B")
            | (
                Primitive::Short,
                "parseShort",
                "(Ljava/lang/String;)S" | "(Ljava/lang/String;I)S",
            ) => {
                return Some(Self::ParseNarrow(source, descriptor.contains(";I)")));
            }
            (_, "<init>", "(Ljava/lang/String;)V")
                if source.number() || source == Primitive::Boolean =>
            {
                return Some(Self::StringConstructor(source));
            }
            (
                Primitive::Int,
                "parseInt" | "parseUnsignedInt",
                "(Ljava/lang/String;)I" | "(Ljava/lang/String;I)I",
            )
            | (
                Primitive::Long,
                "parseLong" | "parseUnsignedLong",
                "(Ljava/lang/String;)J" | "(Ljava/lang/String;I)J",
            ) => {
                return Some(Self::ParseInteger {
                    wide: source == Primitive::Long,
                    explicit_radix: descriptor.contains(";I)"),
                    unsigned: matches!(name, "parseUnsignedInt" | "parseUnsignedLong"),
                });
            }
            (Primitive::Float, "parseFloat", "(Ljava/lang/String;)F")
            | (Primitive::Double, "parseDouble", "(Ljava/lang/String;)D") => {
                return Some(Self::ParseFloating(source));
            }
            (Primitive::Float, "valueOf", "(Ljava/lang/String;)Ljava/lang/Float;")
            | (Primitive::Double, "valueOf", "(Ljava/lang/String;)Ljava/lang/Double;")
            | (
                Primitive::Byte,
                "valueOf",
                "(Ljava/lang/String;)Ljava/lang/Byte;" | "(Ljava/lang/String;I)Ljava/lang/Byte;",
            )
            | (
                Primitive::Short,
                "valueOf",
                "(Ljava/lang/String;)Ljava/lang/Short;" | "(Ljava/lang/String;I)Ljava/lang/Short;",
            )
            | (
                Primitive::Int,
                "valueOf",
                "(Ljava/lang/String;)Ljava/lang/Integer;"
                | "(Ljava/lang/String;I)Ljava/lang/Integer;",
            )
            | (
                Primitive::Long,
                "valueOf",
                "(Ljava/lang/String;)Ljava/lang/Long;" | "(Ljava/lang/String;I)Ljava/lang/Long;",
            ) => {
                return Some(Self::BoxParsed {
                    primitive: source,
                    explicit_radix: descriptor.contains(";I)"),
                });
            }
            (Primitive::Byte, "decode", "(Ljava/lang/String;)Ljava/lang/Byte;")
            | (Primitive::Short, "decode", "(Ljava/lang/String;)Ljava/lang/Short;")
            | (Primitive::Int, "decode", "(Ljava/lang/String;)Ljava/lang/Integer;")
            | (Primitive::Long, "decode", "(Ljava/lang/String;)Ljava/lang/Long;") => {
                return Some(Self::Decode(source));
            }
            (Primitive::Float, "floatToRawIntBits", "(F)I")
            | (Primitive::Double, "doubleToRawLongBits", "(D)J") => {
                return Some(Self::FloatingBits(source, FloatingBits::Raw));
            }
            (Primitive::Float, "floatToIntBits", "(F)I")
            | (Primitive::Double, "doubleToLongBits", "(D)J") => {
                return Some(Self::FloatingBits(source, FloatingBits::Canonical));
            }
            (Primitive::Float, "intBitsToFloat", "(I)F")
            | (Primitive::Double, "longBitsToDouble", "(J)D") => {
                return Some(Self::FloatingBits(source, FloatingBits::Value));
            }
            (Primitive::Float | Primitive::Double, name, descriptor) => {
                if let Some(method) = FloatingClass::lookup(source, name, descriptor) {
                    return Some(method);
                }
            }
            (Primitive::Int, "signum", "(I)I") => return Some(Self::Signum(false)),
            (Primitive::Long, "signum", "(J)I") => return Some(Self::Signum(true)),
            _ => {}
        }
        if name == "toString" {
            if descriptor == "()Ljava/lang/String;" {
                return Some(Self::ToString(source, false));
            }
            if descriptor == format!("({})Ljava/lang/String;", source.descriptor()) {
                return Some(Self::ToString(source, true));
            }
        }
        if name == "toHexString" {
            match (source, descriptor) {
                (Primitive::Int, "(I)Ljava/lang/String;") => return Some(Self::HexString(false)),
                (Primitive::Long, "(J)Ljava/lang/String;") => return Some(Self::HexString(true)),
                _ => {}
            }
        }
        if matches!(source, Primitive::Int | Primitive::Long) {
            let wide = source == Primitive::Long;
            let single = if wide {
                "(J)Ljava/lang/String;"
            } else {
                "(I)Ljava/lang/String;"
            };
            let explicit = if wide {
                "(JI)Ljava/lang/String;"
            } else {
                "(II)Ljava/lang/String;"
            };
            let format = match name {
                "toString" if descriptor == explicit => Some((false, None)),
                "toUnsignedString" if descriptor == explicit => Some((true, None)),
                "toUnsignedString" if descriptor == single => Some((true, Some(10))),
                "toBinaryString" if descriptor == single => Some((true, Some(2))),
                "toOctalString" if descriptor == single => Some((true, Some(8))),
                _ => None,
            };
            if let Some((unsigned, radix)) = format {
                return Some(Self::RadixString {
                    wide,
                    unsigned,
                    radix,
                });
            }
        }
        if name == "equals" && descriptor == "(Ljava/lang/Object;)Z" {
            return Some(Self::Equals(source));
        }
        if name == "hashCode" && descriptor == "()I" {
            return Some(Self::Hash(source));
        }
        if name == "hashCode" && descriptor == format!("({})I", source.descriptor()) {
            return Some(Self::PrimitiveHash(source));
        }
        if name == "compareTo" {
            if descriptor == "(Ljava/lang/Object;)I" {
                return Some(Self::CompareTo(source, true));
            }
            if descriptor == format!("(L{};)I", source.wrapper()) {
                return Some(Self::CompareTo(source, false));
            }
        }
        if name == "compare" && descriptor == format!("({0}{0})I", source.descriptor()) {
            return Some(Self::Compare(source));
        }
        if name == "<init>" && descriptor == format!("({})V", source.descriptor()) {
            return Some(Self::Constructor(source));
        }
        if name == "valueOf" && descriptor == source.factory_descriptor() {
            return Some(Self::Factory(source));
        }
        target
            .filter(|&target| target == source || target.number() && source.number())
            .map(|target| Self::Value { source, target })
    }

    pub fn since(&self) -> u16 {
        match self {
            Self::Extra(method) => method.since(),
            Self::DescribeConstable | Self::ResolveConstant(_) => 12,
            Self::ParseSequence(_) => 9,
            Self::Unsigned(method) => method.since(),
            _ => 8,
        }
    }

    pub fn access(&self) -> u16 {
        use crate::java::classfile::{ABSTRACT, BRIDGE, PUBLIC, STATIC, SYNTHETIC};
        PUBLIC
            | match self {
                Self::Extra(method) => method.flags(),
                Self::Factory(_)
                | Self::Compare(_)
                | Self::Signum(_)
                | Self::Arithmetic(..)
                | Self::PrimitiveHash(_)
                | Self::ToString(_, true)
                | Self::HexString(_)
                | Self::RadixString { .. }
                | Self::ParseBoolean { .. }
                | Self::Property(_)
                | Self::ParseInteger { .. }
                | Self::ParseNarrow(..)
                | Self::Unsigned(_)
                | Self::ParseSequence(_)
                | Self::Bits(..)
                | Self::ParseFloating(_)
                | Self::BoxParsed { .. }
                | Self::Decode(_)
                | Self::FloatingBits(_, _)
                | Self::Classify(_, _, true) => STATIC,
                Self::CompareTo(_, true) | Self::ResolveConstant(true) => BRIDGE | SYNTHETIC,
                Self::NumberValue => ABSTRACT,
                _ => 0,
            }
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let heap = HeapType::Concrete(class);
        let locals = match self {
            Self::Extra(method) => method.emit(class, linker, &mut code)?,
            Self::ResolveConstant(_) => {
                code.push(W::LocalGet(0));
                vec![]
            }
            Self::DescribeConstable => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(super::instant::static_call(
                        class,
                        Builtin::Http(super::http::Class::Optional),
                        "of",
                        "(Ljava/lang/Object;)Ljava/util/Optional;",
                        linker,
                    )?),
                ]);
                vec![]
            }
            Self::Property(method) => method.emit(class, linker, &mut code)?,
            Self::Signum(wide) => {
                let (zero, positive, negative) = if wide {
                    (W::I64Const(0), W::I64GtS, W::I64LtS)
                } else {
                    (W::I32Const(0), W::I32GtS, W::I32LtS)
                };
                code.extend([
                    W::LocalGet(0),
                    zero.clone(),
                    positive,
                    W::LocalGet(0),
                    zero,
                    negative,
                    W::I32Sub,
                ]);
                Vec::new()
            }
            Self::Arithmetic(primitive, operation) => {
                operation.emit(primitive, &mut code);
                Vec::new()
            }
            Self::Unsigned(method) => {
                method.emit(linker, &mut code);
                Vec::new()
            }
            Self::ParseNarrow(primitive, explicit_radix) => {
                parse_narrow(primitive, explicit_radix, class, linker, &mut code)?
            }
            Self::StringConstructor(primitive) => {
                let parse = string_parser(primitive, class, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    W::LocalGet(1),
                    W::Call(parse),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: 0,
                    },
                ]);
                Vec::new()
            }
            Self::Bits(operation, wide) => {
                operation.emit(wide, &mut code);
                Vec::new()
            }
            Self::ParseBoolean { boxed } => {
                let literal = linker
                    .string_literal(&[b't' as u16, b'r' as u16, b'u' as u16, b'e' as u16])
                    .1;
                let (equals, _) = linker.virtual_call(
                    class,
                    &MethodRef {
                        class: Builtin::String.name().into(),
                        name: "equalsIgnoreCase".into(),
                        descriptor: "(Ljava/lang/String;)Z".into(),
                    },
                    false,
                )?;
                code.extend([W::Call(literal), W::LocalGet(0), W::Call(equals)]);
                if boxed {
                    code.push(W::Call(linker.wrapper_factory(Primitive::Boolean)));
                }
                Vec::new()
            }
            Self::ParseFloating(primitive) => {
                let wide = primitive == Primitive::Double;
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let release = linker.classes.target_release();
                let null = linker.exception(Builtin::NullPointerException);
                code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
                let message = match release {
                    8 | 11 => None,
                    17 => Some("Cannot invoke \"String.trim()\" because \"<parameter1>\" is null"),
                    21 => Some("Cannot invoke \"String.trim()\" because \"in\" is null"),
                    _ => Some("Cannot invoke \"String.length()\" because \"in\" is null"),
                };
                if let Some(message) = message {
                    let message = W::Call(super::concat::word(message, linker));
                    super::exceptions::throw_new_with_message(null, message, &mut code);
                } else {
                    code.extend(super::exceptions::throw_new(null));
                }
                code.push(W::End);
                code.extend(super::standard::text(0, string, chars));
                code.extend([
                    W::I32Const(i32::from(wide)),
                    W::I32Const(i32::from(release)),
                    W::Call(linker.import(crate::wasm::archive_runtime::Import::ParseFloating)),
                ]);
                number_parse_error(1, chars, string, linker, &mut code);
                if wide {
                    code.push(W::F64ReinterpretI64);
                } else {
                    code.extend([W::I32WrapI64, W::F32ReinterpretI32]);
                }
                vec![PAYLOAD]
            }
            Self::BoxParsed {
                primitive,
                explicit_radix,
            } => {
                let parser = match primitive {
                    Primitive::Byte => "parseByte",
                    Primitive::Short => "parseShort",
                    Primitive::Int => "parseInt",
                    Primitive::Long => "parseLong",
                    Primitive::Float => "parseFloat",
                    Primitive::Double => "parseDouble",
                    _ => unreachable!("numeric wrapper with a String factory"),
                };
                let radix = if explicit_radix { "I" } else { "" };
                let target = MethodRef {
                    class: primitive.wrapper().into(),
                    name: parser.into(),
                    descriptor: format!("(Ljava/lang/String;{radix}){}", primitive.descriptor()),
                };
                code.push(W::LocalGet(0));
                if explicit_radix {
                    code.push(W::LocalGet(1));
                }
                code.extend([
                    W::Call(linker.call(class, &target, false)?),
                    W::Call(linker.wrapper_factory(primitive)),
                ]);
                Vec::new()
            }
            Self::Decode(primitive @ (Primitive::Byte | Primitive::Short)) => {
                decode::narrow(primitive, class, linker, &mut code)?.to_vec()
            }
            Self::Decode(primitive) => decode::emit(primitive, class, linker, &mut code)?.to_vec(),
            Self::ParseInteger {
                wide,
                explicit_radix,
                unsigned,
            } => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let release = linker.classes.target_release();
                let null_message = if release < 17 {
                    "null"
                } else {
                    "Cannot parse null string"
                };
                let message = linker
                    .string_literal(&null_message.encode_utf16().collect::<Vec<_>>())
                    .1;
                code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
                super::exceptions::throw_new_with_message(
                    linker.exception(Builtin::NumberFormatException),
                    W::Call(message),
                    &mut code,
                );
                code.push(W::End);
                code.extend(super::standard::text(0, string, chars));
                let error = 1 + u32::from(explicit_radix);
                let locals = decimal_prefix(chars, error, explicit_radix, wide, unsigned, &mut code);
                code.extend([
                    if explicit_radix {
                        W::LocalGet(1)
                    } else {
                        W::I32Const(10)
                    },
                    W::I32Const(i32::from(release)),
                    W::I32Const(i32::from(wide)),
                    W::Call(linker.import(if unsigned {
                        crate::wasm::archive_runtime::Import::ParseUnsignedInteger
                    } else {
                        crate::wasm::archive_runtime::Import::ParseSignedInteger
                    })),
                ]);
                number_parse_error(error, chars, string, linker, &mut code);
                if !wide {
                    code.push(W::I32WrapI64);
                }
                locals
            }
            Self::ParseSequence(wide) => sequence_parse::emit(wide, false, class, linker, &mut code)?,
            Self::FloatingBits(primitive, operation) => {
                operation.emit(primitive, &mut code);
                Vec::new()
            }
            Self::Classify(primitive, predicate, static_method) => {
                let mut load = vec![W::LocalGet(0)];
                if !static_method {
                    load.extend([
                        W::RefCastNonNull(heap),
                        W::StructGet {
                            struct_type_index: class,
                            field_index: 0,
                        },
                    ]);
                }
                predicate.emit(primitive, &load, &mut code);
                Vec::new()
            }
            Self::Constructor(primitive) => {
                code.extend([W::LocalGet(0), W::RefCastNonNull(heap), W::LocalGet(1)]);
                code.extend(narrow(primitive.descriptor()));
                code.push(W::StructSet {
                    struct_type_index: class,
                    field_index: 0,
                });
                Vec::new()
            }
            Self::Value { source, target } => {
                code.extend(load_value(class, 0));
                source.convert(target, &mut code);
                Vec::new()
            }
            Self::Factory(primitive) => factory(primitive, class, linker, &mut code)?,
            Self::ToString(primitive, true) => {
                let string = linker.runtime_string();
                return super::standard::StringMethod::ValueOf(super::concat::Argument::Primitive(
                    primitive,
                ))
                .emit(string, linker, code);
            }
            Self::ToString(primitive, false) => {
                let descriptor = match primitive {
                    Primitive::Byte | Primitive::Short => "I",
                    _ => primitive.descriptor(),
                };
                let target = MethodRef {
                    class: Builtin::String.name().into(),
                    name: "valueOf".into(),
                    descriptor: format!("({descriptor})Ljava/lang/String;"),
                };
                code.extend([
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: 0,
                    },
                    W::Call(linker.call(class, &target, false)?),
                ]);
                Vec::new()
            }
            Self::Equals(primitive) => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(heap),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                equal_values(primitive, class, &mut code);
                code.extend([W::Else, W::I32Const(0), W::End]);
                Vec::new()
            }
            Self::Hash(primitive) => hash_value(primitive, class, &mut code),
            Self::PrimitiveHash(primitive) => hash_bits(primitive, &[W::LocalGet(0)], &mut code),
            Self::CompareTo(primitive, bridge) => {
                super::documents::nonnull(1, linker, &mut code);
                if bridge {
                    code.push(W::LocalGet(1));
                    linker.checked_cast(class, 4, &mut code);
                    code.push(W::Drop);
                }
                for parameter in 0..2 {
                    code.extend([
                        W::LocalGet(parameter),
                        W::RefCastNonNull(heap),
                        W::StructGet {
                            struct_type_index: class,
                            field_index: 0,
                        },
                        W::LocalSet(parameter + 2),
                    ]);
                }
                compare(primitive, 2, 3, &mut code);
                vec![
                    primitive.value().unwrap().wasm(),
                    primitive.value().unwrap().wasm(),
                    super::exceptions::PAYLOAD,
                ]
            }
            Self::Compare(primitive) => {
                compare(primitive, 0, 1, &mut code);
                Vec::new()
            }
            Self::NumberValue => {
                code.push(W::Unreachable);
                Vec::new()
            }
            Self::NumberNarrow(primitive) => {
                let method = MethodRef {
                    class: Builtin::Number.name().into(),
                    name: "intValue".into(),
                    descriptor: "()I".into(),
                };
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.virtual_call(class, &method, false)?.0),
                ]);
                Primitive::Int.convert(primitive, &mut code);
                Vec::new()
            }
            Self::HexString(wide) => hex_string(wide, linker, &mut code)?,
            Self::RadixString {
                wide,
                unsigned,
                radix,
            } => {
                let chars = linker.classes.load("[C")?;
                let string = linker.runtime_string();
                code.push(W::LocalGet(0));
                if !wide {
                    code.push(if unsigned {
                        W::I64ExtendI32U
                    } else {
                        W::I64ExtendI32S
                    });
                }
                code.extend([
                    radix.map_or(W::LocalGet(1), W::I32Const),
                    W::I32Const(i32::from(unsigned)),
                    W::I32Const(0),
                    W::ArrayNewDefault(chars),
                    W::Call(linker.import(Import::FormatIntegerRadix)),
                    W::StructNew(string),
                ]);
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

// Consume the String backing array. Return directly for ASCII decimal
// magnitudes that always fit, otherwise leave the original array on the
// stack for Unicode digits, other radices and release-specific diagnostics.
fn decimal_prefix(
    chars: u32,
    error: u32,
    explicit_radix: bool,
    wide: bool,
    unsigned: bool,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let input = error + 1;
    let length = input + 1;
    let index = input + 2;
    let negative = input + 3;
    let digit = input + 4;
    let magnitude = input + 5;
    code.extend([W::LocalSet(input), W::Block(BlockType::Empty)]);
    if explicit_radix {
        code.extend([W::LocalGet(1), W::I32Const(10), W::I32Ne, W::BrIf(0)]);
    }
    code.extend([
        W::LocalGet(input),
        W::ArrayLen,
        W::LocalTee(length),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(input),
        W::I32Const(0),
        W::ArrayGetU(chars),
        W::LocalTee(digit),
        W::I32Const(i32::from(b'-')),
        W::I32Eq,
        W::LocalTee(negative),
    ]);
    if unsigned {
        code.extend([W::BrIf(0), W::I32Const(0)]);
    }
    code.extend([
        W::LocalGet(digit),
        W::I32Const(i32::from(b'+')),
        W::I32Eq,
        W::I32Or,
        W::LocalSet(index),
        // 1..=9 or 1..=18 digits after the optional sign.
        W::LocalGet(length),
        W::LocalGet(index),
        W::I32Sub,
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(if wide { 18 } else { 9 }),
        W::I32GeU,
        W::BrIf(0),
        W::Loop(BlockType::Empty),
        W::LocalGet(input),
        W::LocalGet(index),
        W::ArrayGetU(chars),
        W::I32Const(i32::from(b'0')),
        W::I32Sub,
        W::LocalTee(digit),
        W::I32Const(9),
        W::I32GtU,
        W::BrIf(1),
        W::LocalGet(magnitude),
        W::I64Const(10),
        W::I64Mul,
        W::LocalGet(digit),
        W::I64ExtendI32U,
        W::I64Add,
        W::LocalSet(magnitude),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(index),
        W::LocalGet(length),
        W::I32LtU,
        W::BrIf(0),
        W::End,
    ]);
    if !unsigned {
        code.extend([W::I64Const(0), W::LocalGet(magnitude), W::I64Sub]);
    }
    code.push(W::LocalGet(magnitude));
    if !unsigned {
        code.extend([W::LocalGet(negative), W::Select]);
    }
    if !wide {
        code.push(W::I32WrapI64);
    }
    code.extend([W::Return, W::End, W::LocalGet(input), W::RefAsNonNull]);
    vec![
        PAYLOAD,
        ValType::Ref(wasm_encoder::RefType {
            nullable: true,
            heap_type: HeapType::Concrete(chars),
        }),
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I64,
    ]
}

impl FloatingClass {
    fn lookup(primitive: Primitive, name: &str, descriptor: &str) -> Option<Method> {
        let static_method = match (primitive, descriptor) {
            (Primitive::Float, "(F)Z") | (Primitive::Double, "(D)Z") => true,
            (_, "()Z") => false,
            _ => return None,
        };
        let query = match name {
            "isNaN" => Self::Nan,
            "isInfinite" => Self::Infinite,
            "isFinite" if static_method => Self::Finite,
            _ => return None,
        };
        Some(Method::Classify(primitive, query, static_method))
    }

    fn emit(self, primitive: Primitive, load: &[W<'static>], code: &mut Vec<W<'static>>) {
        let wide = primitive == Primitive::Double;
        code.extend_from_slice(load);
        match self {
            Self::Nan => {
                code.extend_from_slice(load);
                code.push(if wide { W::F64Ne } else { W::F32Ne });
            }
            Self::Infinite | Self::Finite => {
                let finite = matches!(self, Self::Finite);
                if wide {
                    code.extend([
                        W::F64Abs,
                        W::F64Const(f64::INFINITY.into()),
                        if finite { W::F64Lt } else { W::F64Eq },
                    ]);
                } else {
                    code.extend([
                        W::F32Abs,
                        W::F32Const(f32::INFINITY.into()),
                        if finite { W::F32Lt } else { W::F32Eq },
                    ]);
                }
            }
        }
    }
}

impl FloatingBits {
    fn emit(self, primitive: Primitive, code: &mut Vec<W<'static>>) {
        let wide = primitive == Primitive::Double;
        if matches!(self, Self::Canonical) {
            FloatingClass::Nan.emit(primitive, &[W::LocalGet(0)], code);
            code.extend([
                W::If(BlockType::Empty),
                if wide {
                    W::I64Const(0x7ff8000000000000)
                } else {
                    W::I32Const(0x7fc00000)
                },
                W::Return,
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(0),
            match (self, wide) {
                (Self::Value, true) => W::F64ReinterpretI64,
                (Self::Value, false) => W::F32ReinterpretI32,
                (_, true) => W::I64ReinterpretF64,
                (_, false) => W::I32ReinterpretF32,
            },
        ]);
    }
}

pub(super) fn number_parse_error<R: Read + Seek>(
    message: u32,
    chars: u32,
    string: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalTee(message),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(message),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalSet(message),
    ]);
    super::exceptions::throw_new_with_message(
        linker.exception(Builtin::NumberFormatException),
        W::LocalGet(message),
        code,
    );
    code.push(W::End);
}

fn hex_string<R: Read + Seek>(
    wide: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const VALUE: u32 = 1;
    const INDEX: u32 = 2;
    const ARRAY: u32 = 3;
    const DIGIT: u32 = 4;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.push(W::LocalGet(0));
    if !wide {
        code.push(W::I64ExtendI32U);
    }
    code.extend([
        W::LocalSet(VALUE),
        // Round the number of significant bits up to a whole hexadecimal digit.
        W::I32Const(64 + 3),
        W::LocalGet(VALUE),
        W::I64Clz,
        W::I32WrapI64,
        W::I32Sub,
        W::I32Const(2),
        W::I32ShrU,
        W::LocalTee(INDEX),
        W::I32Const(1),
        W::LocalGet(INDEX),
        W::Select,
        W::LocalTee(INDEX),
        W::ArrayNewDefault(chars),
        W::LocalSet(ARRAY),
        W::Loop(BlockType::Empty),
        W::LocalGet(ARRAY),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(INDEX),
        W::LocalGet(VALUE),
        W::I32WrapI64,
        W::I32Const(15),
        W::I32And,
        W::LocalSet(DIGIT),
        W::LocalGet(DIGIT),
        W::I32Const(i32::from(b'0')),
        W::I32Const(i32::from(b'a' - 10)),
        W::LocalGet(DIGIT),
        W::I32Const(10),
        W::I32LtU,
        W::Select,
        W::I32Add,
        W::ArraySet(chars),
        W::LocalGet(VALUE),
        W::I64Const(4),
        W::I64ShrU,
        W::LocalSet(VALUE),
        W::LocalGet(INDEX),
        W::BrIf(0),
        W::End,
        W::LocalGet(ARRAY),
        W::StructNew(string),
    ]);
    Ok(vec![ValType::I64, ValType::I32, PAYLOAD, ValType::I32])
}

fn hash_value(primitive: Primitive, class: u32, code: &mut Vec<W<'static>>) -> Vec<ValType> {
    let load = [
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index: 0,
        },
    ];
    hash_bits(primitive, &load, code)
}

fn hash_bits(
    primitive: Primitive,
    load: &[W<'static>],
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    code.extend_from_slice(load);
    if matches!(primitive, Primitive::Float | Primitive::Double) {
        code.extend_from_slice(load);
        let is_float = primitive == Primitive::Float;
        code.extend([
            if is_float { W::F32Ne } else { W::F64Ne },
            W::If(BlockType::Result(if is_float {
                ValType::I32
            } else {
                ValType::I64
            })),
            if is_float {
                W::I32Const(0x7fc00000)
            } else {
                W::I64Const(0x7ff8000000000000)
            },
            W::Else,
        ]);
        code.extend_from_slice(load);
        code.extend([
            if is_float {
                W::I32ReinterpretF32
            } else {
                W::I64ReinterpretF64
            },
            W::End,
        ]);
    }
    if matches!(primitive, Primitive::Long | Primitive::Double) {
        code.extend([
            W::LocalTee(1),
            W::LocalGet(1),
            W::I64Const(32),
            W::I64ShrU,
            W::I64Xor,
            W::I32WrapI64,
        ]);
        return vec![ValType::I64];
    }
    if primitive == Primitive::Boolean {
        code.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1231),
            W::Else,
            W::I32Const(1237),
            W::End,
        ]);
    }
    Vec::new()
}

pub(super) fn load_value(class: u32, receiver: u32) -> [W<'static>; 3] {
    [
        W::LocalGet(receiver),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index: 0,
        },
    ]
}

fn equal_values(primitive: Primitive, class: u32, code: &mut Vec<W<'static>>) {
    for receiver in 0..2 {
        code.extend(load_value(class, receiver));
        match primitive {
            Primitive::Float => code.push(W::I32ReinterpretF32),
            Primitive::Double => code.push(W::I64ReinterpretF64),
            _ => {}
        }
    }
    code.push(match primitive {
        Primitive::Long | Primitive::Double => W::I64Eq,
        _ => W::I32Eq,
    });
    if matches!(primitive, Primitive::Float | Primitive::Double) {
        for receiver in 0..2 {
            code.extend(load_value(class, receiver));
            code.extend(load_value(class, receiver));
            code.push(if primitive == Primitive::Float {
                W::F32Ne
            } else {
                W::F64Ne
            });
        }
        code.extend([W::I32And, W::I32Or]);
    }
}

fn factory<R: Read + Seek>(
    primitive: Primitive,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    linker.builtin_instance(Builtin::Wrapper(primitive));
    code.push(W::LocalGet(0));
    code.extend(narrow(primitive.descriptor()));
    let Some((first, count)) = primitive.cache() else {
        code.push(W::StructNew(class));
        return Ok(Vec::new());
    };
    code.push(W::LocalSet(0));
    let is_long = primitive == Primitive::Long;
    // Unsigned comparison after subtraction handles both ends of the signed range.
    code.push(W::LocalGet(0));
    if is_long {
        code.extend([
            W::I64Const(i64::from(first)),
            W::I64Sub,
            W::I64Const(i64::from(count)),
            W::I64GeU,
        ]);
    } else {
        code.extend([W::I32Const(first), W::I32Sub, W::I32Const(count), W::I32GeU]);
    }
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::StructNew(class),
        W::Return,
        W::End,
    ]);
    let array = linker
        .classes
        .load(&format!("[L{};", primitive.wrapper()))?;
    let global = linker.builtin_global(
        &format!("{}/valueOf-cache", primitive.wrapper()),
        Value::Ref(array),
    );
    let heap = HeapType::Concrete(array);
    code.extend([
        W::GlobalGet(global),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(count),
        W::ArrayNewDefault(array),
        W::GlobalSet(global),
        W::End,
        W::LocalGet(0),
    ]);
    if is_long {
        code.push(W::I32WrapI64);
    }
    code.extend([
        W::I32Const(first),
        W::I32Sub,
        W::LocalSet(1),
        W::GlobalGet(global),
        W::RefCastNonNull(heap),
        W::LocalGet(1),
        W::ArrayGet(array),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::GlobalGet(global),
        W::RefCastNonNull(heap),
        W::LocalGet(1),
        W::LocalGet(0),
        W::StructNew(class),
        W::LocalTee(2),
        W::ArraySet(array),
        W::End,
        W::LocalGet(2),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}

fn string_parser<R: Read + Seek>(
    primitive: Primitive,
    caller: u32,
    linker: &mut Linker<R>,
) -> Result<u32> {
    let name = match primitive {
        Primitive::Boolean => "parseBoolean",
        Primitive::Byte => "parseByte",
        Primitive::Short => "parseShort",
        Primitive::Int => "parseInt",
        Primitive::Long => "parseLong",
        Primitive::Float => "parseFloat",
        Primitive::Double => "parseDouble",
        Primitive::Char | Primitive::Void => unreachable!(),
    };
    linker.call(
        caller,
        &MethodRef {
            class: primitive.wrapper().into(),
            name: name.into(),
            descriptor: format!("(Ljava/lang/String;){}", primitive.descriptor()),
        },
        false,
    )
}

fn parse_narrow<R: Read + Seek>(
    primitive: Primitive,
    explicit_radix: bool,
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let parsed = 1 + u32::from(explicit_radix);
    let text = parsed + 1;
    let radix = if explicit_radix {
        W::LocalGet(1)
    } else {
        W::I32Const(10)
    };
    let parse = MethodRef {
        class: "java/lang/Integer".into(),
        name: "parseInt".into(),
        descriptor: "(Ljava/lang/String;I)I".into(),
    };
    let decimal = MethodRef {
        class: "java/lang/String".into(),
        name: "valueOf".into(),
        descriptor: "(I)Ljava/lang/String;".into(),
    };
    code.extend([
        W::LocalGet(0),
        radix.clone(),
        W::Call(linker.call(caller, &parse, false)?),
        W::LocalTee(parsed),
    ]);
    code.extend(narrow(primitive.descriptor()));
    code.extend([
        W::LocalGet(parsed),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::Call(super::concat::word("Value out of range. Value:\"", linker)),
        W::LocalGet(0),
        W::Call(super::concat::word("\" Radix:", linker)),
        radix,
        W::Call(linker.call(caller, &decimal, false)?),
        W::Call(linker.concatenate_strings(4)),
        W::LocalSet(text),
    ]);
    super::exceptions::throw_new_with_message(
        linker.exception(Builtin::NumberFormatException),
        W::LocalGet(text),
        code,
    );
    code.extend([W::End, W::LocalGet(parsed)]);
    Ok(vec![ValType::I32, PAYLOAD])
}

fn compare(primitive: Primitive, left: u32, right: u32, code: &mut Vec<W<'static>>) {
    let (less, greater) = match primitive {
        Primitive::Float => (W::F32Lt, W::F32Gt),
        Primitive::Double => (W::F64Lt, W::F64Gt),
        Primitive::Long => (W::I64LtS, W::I64GtS),
        Primitive::Int => (W::I32LtS, W::I32GtS),
        _ => {
            code.extend([W::LocalGet(left), W::LocalGet(right), W::I32Sub]);
            return;
        }
    };
    let floating = matches!(primitive, Primitive::Float | Primitive::Double);
    if floating {
        for (operation, sign) in [(less, -1), (greater, 1)] {
            code.extend([
                W::LocalGet(left),
                W::LocalGet(right),
                operation,
                W::If(BlockType::Empty),
                W::I32Const(sign),
                W::Return,
                W::End,
            ]);
        }
        // Java compares canonicalized bit patterns when the numeric comparisons
        // are both false, distinguishing negative zero and ordering NaNs last.
        let (ty, nan, unequal, reinterpret, lt, gt) = if primitive == Primitive::Float {
            (
                ValType::I32,
                W::I32Const(0x7fc00000),
                W::F32Ne,
                W::I32ReinterpretF32,
                W::I32LtS,
                W::I32GtS,
            )
        } else {
            (
                ValType::I64,
                W::I64Const(0x7ff8000000000000),
                W::F64Ne,
                W::I64ReinterpretF64,
                W::I64LtS,
                W::I64GtS,
            )
        };
        for operation in [gt, lt] {
            for operand in [left, right] {
                code.extend([
                    W::LocalGet(operand),
                    W::LocalGet(operand),
                    unequal.clone(),
                    W::If(BlockType::Result(ty)),
                    nan.clone(),
                    W::Else,
                    W::LocalGet(operand),
                    reinterpret.clone(),
                    W::End,
                ]);
            }
            code.push(operation);
        }
    } else {
        code.extend([
            W::LocalGet(left),
            W::LocalGet(right),
            greater,
            W::LocalGet(left),
            W::LocalGet(right),
            less,
        ]);
    }
    code.push(W::I32Sub);
}
