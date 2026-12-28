//! Application color spaces and built-in ICC profiles for headless images.

use super::*;
mod profile;
pub(in crate::wasm::bytecode) const ICC: Builtin = Builtin::Desktop(IccColorSpace);
pub(super) const ICC_FIELDS: &[ValType] = &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::Ref(wasm_encoder::RefType::EXTERNREF)];
pub(super) const BMP_PLAN: u32 = 9;
const PROFILE_REF: u32 = 3;
const NEED_SCALE: u32 = 4;
const MIN: u32 = 5;
const MAX: u32 = 6;
const DIFF: u32 = 7;
const INVERSE: u32 = 8;
pub(super) const PROFILE_DATA: u32 = profile::DATA;

pub(in crate::wasm::bytecode) const SPACE: Builtin = Builtin::Desktop(ColorSpace);
pub(super) const LOOKUP: &str = "(I)Ljava/awt/color/ColorSpace;";
pub(super) const SRGB: i32 = 1000;
const XYZ: i32 = 1001;
pub(super) const PHOTO_YCC: i32 = 1002;
pub(super) const GRAY: i32 = 1003;
pub(super) const LINEAR_RGB: i32 = 1004;
// ID zero denotes an application-defined color space. Java type and
// component count remain independent of the built-in profile identifier.
const ID: u32 = 0;
const KIND: u32 = 1;
const COUNT: u32 = 2;
const CMYK: i32 = -1;

pub(super) fn cmyk<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let cache = linker.object_constant(SPACE, "SimpleCMYK").index;
    code.extend([
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(CMYK),
        W::I32Const(9),
        W::I32Const(4),
        W::StructNew(linker.builtin_instance(Builtin::Desktop(SimpleCmykColorSpace))),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
}

#[derive(Clone, Copy)]
struct Layout {
    id: i32,
    name: &'static str,
    kind: i32,
    count: i32,
}

const COMPONENT_NAMES: &[&[&str]] = &[
    &["X", "Y", "Z"],
    &["L", "a", "b"],
    &["L", "u", "v"],
    &["Y", "Cb", "Cr"],
    &["Y", "x", "y"],
    &["Red", "Green", "Blue"],
    &["Gray"],
    &["Hue", "Saturation", "Value"],
    &["Hue", "Lightness", "Saturation"],
    &["Cyan", "Magenta", "Yellow", "Black"],
    &["Cyan", "Magenta", "Yellow"],
];
const SPACES: &[Layout] = &[
    Layout {
        id: CMYK,
        name: "SimpleCMYK",
        kind: 9,
        count: 4,
    },
    Layout {
        id: SRGB,
        name: "sRGB",
        kind: 5,
        count: 3,
    },
    Layout {
        id: XYZ,
        name: "CIEXYZ",
        kind: 0,
        count: 3,
    },
    Layout {
        id: PHOTO_YCC,
        name: "PYCC",
        kind: 13,
        count: 3,
    },
    Layout {
        id: GRAY,
        name: "GRAY",
        kind: 6,
        count: 1,
    },
    Layout {
        id: LINEAR_RGB,
        name: "LINEAR_RGB",
        kind: 5,
        count: 3,
    },
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Initialize,
    Transform,
    Convert { endpoint: i32, reverse: bool },
    Instance,
    Profile(bool),
    WithProfile,
    ProfileClass,
    Version(i32),
    Data(bool),
    SetData,
    Resolve,
    LoadBytes,
    Stream(bool),
    File(bool),
    WhitePoint,
    Matrix,
    Curve(bool, bool),
    ConnectionSpace,
    IsSrgb,
    Kind,
    Channels,
    Name,
    Limit(bool),
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode::desktop) fn] class, name, descriptor => Self;
        (IccProfileGray | IccProfileRgb, "getMediaWhitePoint", "()[F") => Self::WhitePoint,
        (IccProfileRgb, "getMatrix", "()[[F") => Self::Matrix,
        (IccProfileGray, "getGamma", "()F") => Self::Curve(false,false),
        (IccProfileGray, "getTRC", "()[S") => Self::Curve(false,true),
        (IccProfileRgb, "getGamma", "(I)F") => Self::Curve(true,false),
        (IccProfileRgb, "getTRC", "(I)[S") => Self::Curve(true,true),
        (IccProfile, "getInstance", "(I)Ljava/awt/color/ICC_Profile;") => Self::Profile(true),
        (IccProfile, "getMajorVersion", "()I") => Self::Version(8),
        (IccProfile, "getMinorVersion", "()I") => Self::Version(9),
        (IccProfile, "readResolve", "()Ljava/lang/Object;") => Self::Resolve,
        (IccProfile, "setData", "(I[B)V") => Self::SetData,
        (IccProfile, "getData", "()[B") => Self::Data(false),
        (IccProfile, "getData", "(I)[B") => Self::Data(true),
        (IccProfile, "getInstance", "([B)Ljava/awt/color/ICC_Profile;") => Self::LoadBytes,
        (IccProfile, "getInstance", "(Ljava/io/InputStream;)Ljava/awt/color/ICC_Profile;") => Self::Stream(false),
        (IccProfile, "getInstance", "(Ljava/lang/String;)Ljava/awt/color/ICC_Profile;") => Self::File(false),
        (IccProfile, "write", "(Ljava/io/OutputStream;)V") => Self::Stream(true),
        (IccProfile, "write", "(Ljava/lang/String;)V") => Self::File(true),
        (IccProfile, "getPCSType", "()I") => Self::ConnectionSpace,
        (IccProfile, "getProfileClass", "()I") => Self::ProfileClass,
        (IccProfile, "getColorSpaceType", "()I") => Self::Kind,
        (IccProfile, "getNumComponents", "()I") => Self::Channels,
        (IccColorSpace, "toRGB", "([F)[F") => Self::Convert {endpoint:SRGB, reverse:false},
        (IccColorSpace, "fromRGB", "([F)[F") => Self::Convert {endpoint:SRGB, reverse:true},
        (IccColorSpace, "toCIEXYZ", "([F)[F") => Self::Convert {endpoint:XYZ, reverse:false},
        (IccColorSpace, "fromCIEXYZ", "([F)[F") => Self::Convert {endpoint:XYZ, reverse:true},
        (IccColorSpace, "getProfile", "()Ljava/awt/color/ICC_Profile;") => Self::Profile(false),
        (IccColorSpace, "<init>", "(Ljava/awt/color/ICC_Profile;)V") => Self::WithProfile,
        (ColorSpace, "<init>", "(II)V") => Self::Initialize,
        (ColorSpace, "toRGB" | "fromRGB" | "toCIEXYZ" | "fromCIEXYZ", "([F)[F") => Self::Transform,
        (ColorSpace, "getInstance", LOOKUP) => Self::Instance,
        (ColorSpace, "isCS_sRGB", "()Z") => Self::IsSrgb,
        (ColorSpace, "getType", "()I") => Self::Kind,
        (ColorSpace, "getNumComponents", "()I") => Self::Channels,
        (ColorSpace, "getName", "(I)Ljava/lang/String;") => Self::Name,
        (ColorSpace | IccColorSpace, "getMinValue", "(I)F") => Self::Limit(false),
        (ColorSpace | IccColorSpace, "getMaxValue", "(I)F") => Self::Limit(true),
    }

    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::Initialize | Self::Resolve) {
            return PROTECTED;
        }
        if matches!(self, Self::Transform) {
            return PUBLIC | ABSTRACT;
        }
        PUBLIC
            | if matches!(
                self,
                Self::Instance
                    | Self::Profile(true)
                    | Self::LoadBytes
                    | Self::Stream(false)
                    | Self::File(false)
            ) {
                STATIC
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Version(_)
            | Self::SetData
            | Self::Data(_)
            | Self::Stream(_)
            | Self::File(_)
            | Self::LoadBytes => return profile::emit(self, class, linker, code),
            Self::Resolve => rectangle::get(
                class,
                0,
                crate::wasm::bytecode::resource::serialization::platform::ICC_RESOLVED,
                code,
            ),
            Self::Transform => code.push(W::Unreachable),
            Self::Convert { endpoint, reverse } => {
                convert(class, endpoint, reverse, linker, code)?;
                return Ok(if reverse { vec![ValType::F32, ValType::F32, PAYLOAD] } else { vec![PAYLOAD] });
            }
            Self::Initialize => {
                for field_index in [KIND, COUNT] {
                    code.extend([
                        W::LocalGet(0),
                        W::RefCastNonNull(HeapType::Concrete(class)),
                        W::LocalGet(field_index),
                        W::StructSet {
                            struct_type_index: class,
                            field_index,
                        },
                    ]);
                }
            }
            Self::Instance => instance(false, 0, linker, code),
            Self::Profile(factory) => {
                if !factory {
                    rectangle::get(class, 0, PROFILE_REF, code);
                    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                    rectangle::get(class, 0, PROFILE_REF, code);
                    code.extend([W::Return, W::End]);
                    identity(class, code);
                    code.push(W::LocalSet(1));
                }
                instance(true, u32::from(!factory), linker, code);
                if !factory {
                    return Ok(vec![ValType::I32]);
                }
            }
            Self::WithProfile => {
                use crate::wasm::bytecode::documents::{cast, field, nonnull};
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    W::StructSet {
                        struct_type_index: class,
                        field_index: PROFILE_REF,
                    },
                    W::LocalGet(0),
                    cast(class),
                    W::I32Const(1),
                    W::StructSet { struct_type_index: class, field_index: NEED_SCALE },
                ]);
                for field_index in [ID, KIND, COUNT] {
                    code.extend([W::LocalGet(0), cast(class)]);
                    field(
                        linker.builtin_instance(Builtin::Desktop(IccProfile)),
                        field_index,
                        1,
                        code,
                    );
                    code.push(W::StructSet {
                        struct_type_index: class,
                        field_index,
                    });
                }
            }
            Self::WhitePoint | Self::Matrix | Self::Curve(..) => {
                return profile::emit(self, class, linker, code);
            }
            Self::IsSrgb => {
                // Only the canonical instance is sRGB, even with a shared profile.
                let srgb = linker.object_constant(SPACE, "sRGB").index;
                code.extend([W::LocalGet(0), W::GlobalGet(srgb), W::RefEq]);
            }
            Self::ConnectionSpace | Self::ProfileClass => {
                let pcs = matches!(self, Self::ConnectionSpace);
                profile::header(class, pcs, linker, code)?;
                if pcs {
                    code.push(W::I32Const(0)); // TYPE_XYZ
                } else {
                    for (space, kind) in [(XYZ, 5), (PHOTO_YCC, 4)] {
                        when_space(class, space, code);
                        code.extend([W::I32Const(kind), W::Return, W::End]);
                    }
                    code.push(W::I32Const(1)); // CLASS_DISPLAY
                }
                return Ok(vec![PAYLOAD, ValType::I32]);
            }
            Self::Kind => rectangle::get(class, 0, KIND, code),
            Self::Channels => rectangle::get(class, 0, COUNT, code),
            Self::Name => {
                check_component(class, linker, code)?;
                for (kind, names) in COMPONENT_NAMES.iter().enumerate() {
                    rectangle::get(class, 0, KIND, code);
                    code.extend([W::I32Const(kind as i32), W::I32Eq, W::If(BlockType::Empty)]);
                    for (index, name) in names.iter().enumerate() {
                        code.extend([
                            W::LocalGet(1),
                            W::I32Const(index as i32),
                            W::I32Eq,
                            W::If(BlockType::Empty),
                            literal(name, linker),
                            W::Return,
                            W::End,
                        ]);
                    }
                    crate::wasm::bytecode::documents::throw(
                        Builtin::ArrayIndexOutOfBoundsException,
                        linker,
                        code,
                    );
                    code.push(W::End);
                }
                code.extend([
                    literal("Unnamed color component(", linker),
                    W::LocalGet(1),
                    W::Call(static_call(
                        class,
                        Builtin::String,
                        "valueOf",
                        "(I)Ljava/lang/String;",
                        linker,
                    )?),
                    literal(")", linker),
                    W::Call(linker.concatenate_strings(3)),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Limit(maximum) => {
                check_component(class, linker, code)?;
                if maximum {
                    code.extend([
                        W::F32Const((65_535.0f32 / 32_768.0).into()),
                        W::F32Const(1.0f32.into()),
                    ]);
                    identity(class, code);
                    code.extend([W::I32Const(XYZ), W::I32Eq, W::Select]);
                } else {
                    code.push(W::F32Const(0.0f32.into()));
                }
                return Ok(vec![PAYLOAD]);
            }
        }
        Ok(Vec::new())
    }
}

fn identity(class: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::StructGet {
            struct_type_index: class,
            field_index: ID,
        },
    ]);
}

fn when_space(class: u32, id: i32, code: &mut Vec<W<'static>>) {
    identity(class, code);
    code.extend([W::I32Const(id), W::I32Eq, W::If(BlockType::Empty)]);
}

fn instance<R: Read + Seek>(
    profile: bool,
    slot: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let owner = if profile {
        Builtin::Desktop(IccProfile)
    } else {
        SPACE
    };
    for &space in SPACES.iter().filter(|s| s.id != CMYK) {
        let kind = match (profile, space.id) {
            (false, _) => IccColorSpace,
            (true, SRGB | LINEAR_RGB) => IccProfileRgb,
            (true, GRAY) => IccProfileGray,
            _ => IccProfile,
        };
        let class = linker.builtin_instance(Builtin::Desktop(kind));
        let cache = linker.object_constant(owner, space.name).index;
        code.extend([
            W::LocalGet(slot),
            W::I32Const(space.id),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::GlobalGet(cache),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(space.id),
            W::I32Const(space.kind),
            W::I32Const(space.count),
        ]);
        if profile {
            code.push(W::RefNull(crate::wasm::bytecode::link::NULL_REF));
        }
        // Lazy built-in profile data, or the optional profile reference of a space.
        code.push(W::RefNull(crate::wasm::bytecode::link::NULL_REF));
        if !profile {
            code.push(W::I32Const(1));
            code.extend((0..4).map(|_| crate::wasm::bytecode::NIL));
            code.push(W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type));
        }
        code.extend([
            W::StructNew(class),
            W::GlobalSet(cache),
            W::End,
            W::GlobalGet(cache),
            W::Return,
            W::End,
        ]);
    }
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        literal("Unknown color space", linker),
        code,
    );
}

fn check_component<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(1));
    rectangle::get(class, 0, COUNT, code);
    code.extend([W::I32GeU, W::If(BlockType::Empty)]);
    let string = static_call(
        class,
        Builtin::String,
        "valueOf",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        literal("Component index out of range: ", linker),
        W::LocalGet(1),
        W::Call(string),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(2),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(2),
        code,
    );
    code.push(W::End);
    Ok(())
}

/// Return the ID for fast built-in conversions, or zero for color spaces
/// that require Java dispatch. A constructed ICC_ColorSpace can share a
/// standard ID while retaining a distinct profile with modified tags.
pub(super) fn fast_id<R: Read + Seek>(
    space: impl Fn(&mut Vec<W<'static>>),
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    use W::*;
    let icc = l.classes.load_builtin(Builtin::Desktop(IccColorSpace));
    let base = l.classes.load_builtin(SPACE);
    space(c);
    c.extend([
        RefTestNonNull(HeapType::Concrete(icc)),
        If(BlockType::Result(ValType::I32)),
    ]);
    space(c);
    c.extend([
        RefCastNonNull(HeapType::Concrete(icc)),
        StructGet {
            struct_type_index: icc,
            field_index: PROFILE_REF,
        },
        RefIsNull,
    ]);
    // PhotoYCC has no packed RGB fast path.
    space(c);
    c.extend([
        RefCastNonNull(HeapType::Concrete(base)),
        StructGet {
            struct_type_index: base,
            field_index: ID,
        },
        I32Const(PHOTO_YCC),
        I32Ne,
        I32And,
        Else,
        I32Const(1),
        End,
        If(BlockType::Result(ValType::I32)),
    ]);
    space(c);
    c.extend([
        RefCastNonNull(HeapType::Concrete(base)),
        StructGet {
            struct_type_index: base,
            field_index: ID,
        },
        Else,
        I32Const(0),
        End,
    ]);
}

/// Borrow the current profile data for the duration of the host call. The
/// input and result component arrays remain in WasmGC.
fn convert<R: Read + Seek>(
    class: u32,
    endpoint: i32,
    reverse: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::documents::{cast, nonnull, throw};
    use W::*;
    let floats = linker.classes.load("[F")?;
    nonnull(1, linker, code);
    code.extend([LocalGet(1), cast(floats), ArrayLen]);
    if reverse {
        code.push(I32Const(3));
    } else {
        rectangle::get(class, 0, COUNT, code);
    }
    code.extend([I32LtU, If(BlockType::Empty)]);
    throw(Builtin::ArrayIndexOutOfBoundsException, linker, code);
    code.push(End);
    code.extend([
        LocalGet(0), cast(class), I32Const(0),
        StructSet { struct_type_index: class, field_index: NEED_SCALE },
        LocalGet(0),
    ]);
    profile_data(linker, code)?;
    // The three-component host ABI cannot transport a black channel.
    // Dispatch before dropping or extending any samples.
    let profile = if reverse { 4 } else { 2 };
    code.push(LocalSet(profile));
    when_space(class, CMYK, code);
    code.extend([
        LocalGet(profile), cast(linker.classes.load("[B")?),
        I32Const(endpoint), I32Const(i32::from(reverse)),
        LocalGet(1), cast(floats),
        Call(linker.import(crate::wasm::archive_runtime::Import::ImageIccCmyk)),
        LocalTee(1), RefIsNull, If(BlockType::Empty),
    ]);
    throw(Builtin::Desktop(ProfileDataException), linker, code);
    code.extend([
        End, LocalGet(1), cast(floats), ArrayLen, I32Eqz, If(BlockType::Empty),
    ]);
    throw(Builtin::Desktop(CmmException), linker, code);
    code.extend([
        End, LocalGet(1), Return, End,
        LocalGet(profile), RefCastNullable(HeapType::Concrete(linker.classes.load("[B")?)),
    ]);
    if reverse {
        code.push(I32Const(endpoint));
    }
    identity(class, code);
    if !reverse {
        code.push(I32Const(endpoint));
    }
    code.push(I32Const(i32::from(reverse)));
    for i in 0..3 {
        let optional = !reverse && i != 0;
        if optional {
            identity(class, code);
            code.extend([
                I32Const(GRAY),
                I32Eq,
                If(BlockType::Result(ValType::F32)),
                F32Const(0.0f32.into()),
                Else,
            ]);
        }
        code.extend([LocalGet(1), cast(floats), I32Const(i), ArrayGet(floats)]);
        if optional {
            code.push(End);
        }
    }
    code.push(Call(
        linker.import(crate::wasm::archive_runtime::Import::ImageIccColor),
    ));
    code.extend([I32Eqz, If(BlockType::Empty)]);
    throw(Builtin::Desktop(ProfileDataException), linker, code);
    code.push(End);
    if reverse {
        code.extend([LocalSet(3), LocalSet(2)]);
        // Keep the first result on the stack, then allocate and populate the
        // destination using its declared component count.
        rectangle::get(class, 0, COUNT, code);
        code.extend([ArrayNew(floats), LocalSet(1)]);
        when_space(class, GRAY, code);
        code.extend([LocalGet(1), Return, End]);
        for i in 1..=2 {
            code.extend([
                LocalGet(1),
                cast(floats),
                I32Const(i),
                LocalGet(i as u32 + 1),
                ArraySet(floats),
            ]);
        }
        code.push(LocalGet(1));
    } else {
        code.push(ArrayNewFixed {
            array_type_index: floats,
            array_size: 3,
        });
    }
    Ok(())
}

/// Consume an ICC_ColorSpace receiver and leave its optional byte array.
pub(super) fn profile_data<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::documents::cast;
    use W::*;
    let profile_class = linker.classes.load_builtin(Builtin::Desktop(IccProfile));
    let bytes = linker.classes.load("[B")?;
    code.extend([
        Call(virtual_call(
            Builtin::Desktop(IccColorSpace),
            "getProfile",
            "()Ljava/awt/color/ICC_Profile;",
            linker,
        )?),
        cast(profile_class),
        StructGet {
            struct_type_index: profile_class,
            field_index: profile::DATA,
        },
        RefCastNullable(HeapType::Concrete(bytes)),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn serial_slot(name: &str) -> Option<u32> {
    Some(match name {
        "type" => KIND,
        "numComponents" => COUNT,
        "thisProfile" => PROFILE_REF,
        "needScaleInit" => NEED_SCALE,
        "minVal" => MIN,
        "maxVal" => MAX,
        "diffMinMax" => DIFF,
        "invDiffMinMax" => INVERSE,
        _ => return None,
    })
}

// Built-in spaces normally keep only an ID. Materialize the same
// scaling arrays as ICC_ColorSpace when an object stream needs those fields.
pub(in crate::wasm::bytecode) fn prepare_stream<R: Read + Seek>(
    class: u32,
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::documents::cast;
    use W::*;
    let array = linker.classes.load("[F")?;
    let get = |slot, code: &mut Vec<W<'static>>| rectangle::get(class, receiver, slot, code);
    let store = |field_index| StructSet { struct_type_index: class, field_index };
    for slot in [MIN, MAX, DIFF, INVERSE] {
        get(slot, code);
        code.push(RefIsNull);
        if matches!(slot, DIFF | INVERSE) {
            get(NEED_SCALE, code);
            code.extend([I32Eqz, I32And]);
        }
        code.extend([If(BlockType::Empty), LocalGet(receiver), cast(class)]);
        if slot == MIN {
            code.push(F32Const(0.0f32.into()));
        } else {
            if slot == INVERSE {
                code.push(F32Const(65535.0f32.into()));
            }
            code.extend([F32Const((65535.0f32 / 32768.0).into()), F32Const(1.0f32.into())]);
            get(KIND, code);
            code.extend([I32Eqz, Select]); // TYPE_XYZ has a larger range.
            if slot == INVERSE {
                code.push(F32Div);
            }
        }
        get(COUNT, code);
        code.extend([ArrayNew(array), store(slot), End]);
    }
    Ok(())
}

pub(in crate::wasm::bytecode) fn restore_profile<R: Read + Seek>(
    class: u32,
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::documents::{cast, field};
    use W::*;
    let profile = Builtin::Desktop(IccProfile);
    let layout = linker.classes.load_builtin(profile);
    field(class, PROFILE_REF, receiver, code);
    code.extend([
        RefIsNull, If(BlockType::Empty), LocalGet(receiver), cast(class), I32Const(SRGB),
        Call(static_call(class, profile, "getInstance", "(I)Ljava/awt/color/ICC_Profile;", linker)?),
        StructSet { struct_type_index: class, field_index: PROFILE_REF }, End,
        LocalGet(receiver), cast(class),
    ]);
    field(class, PROFILE_REF, receiver, code);
    code.extend([
        cast(layout),
        StructGet { struct_type_index: layout, field_index: ID },
        StructSet { struct_type_index: class, field_index: ID },
    ]);
    Ok(())
}
