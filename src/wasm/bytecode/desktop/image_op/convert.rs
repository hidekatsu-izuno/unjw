//! Profile selection, raster layout and row transfer for ColorConvertOp.
use super::*;
use crate::wasm::{
    archive_runtime::{Import, image_storage as storage},
    bytecode::crypto::clone_array,
};
use W::*;
const OP: Builtin = Builtin::Desktop(ColorConvertOp);
// Slot 2 is exposed via getICC_Profiles only for the array constructor.
// Slot 3 keeps the effective profile references for all constructors.
const EFFECTIVE: u32 = 3;
const ICC: Builtin = Builtin::Desktop(IccColorSpace);
const PROFILE: Builtin = Builtin::Desktop(IccProfile);
const PROFILES: &str = "[Ljava/awt/color/ICC_Profile;";
const E: BlockType = BlockType::Empty;
const BAD: Builtin = Builtin::IllegalArgumentException;
const NUM: u32 = 3;
const FROM: u32 = 4;
const TO: u32 = 5;
const TMP: u32 = 6;
const CHAIN: u32 = 7;
const ALPHA: u32 = 8;
type Code = Vec<W<'static>>;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Spaces(u32),
    Profiles,
    Get,
    Create(bool),
    Filter(bool),
}
fn set(class: u32, slot: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index: slot,
    }
}
pub(super) fn emit<T: Read + Seek>(
    op: Op,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let ints = l.classes.load("[I")?;
    match op {
        Op::Spaces(n) => {
            for i in 1..=n {
                nonnull(i, l, c);
            }
            c.extend([LocalGet(0), cast(class)]);
            for i in 1..=n {
                rectangle::get(l.classes.load_builtin(color_space::SPACE), i, 0, c);
            }
            c.extend([
                ArrayNewFixed {
                    array_type_index: ints,
                    array_size: n,
                },
                set(class, 0),
                LocalGet(0),
                cast(class),
                LocalGet(n + 1),
                set(class, 1),
            ]);
            c.extend([LocalGet(0), cast(class)]);
            let icc = l.classes.load_builtin(ICC);
            for i in 1..=n {
                c.extend([
                    LocalGet(i),
                    RefTestNonNull(HeapType::Concrete(icc)),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(i),
                    Call(virtual_call(
                        ICC,
                        "getProfile",
                        "()Ljava/awt/color/ICC_Profile;",
                        l,
                    )?),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            c.extend([
                ArrayNewFixed {
                    array_type_index: l.classes.load(PROFILES)?,
                    array_size: n,
                },
                set(class, EFFECTIVE),
            ]);
            Ok(vec![])
        }
        Op::Profiles => {
            let profiles = l.classes.load(PROFILES)?;
            nonnull(1, l, c);
            clone_array(profiles, 1, 4, 3, false, c);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(4),
                set(class, 2),
                LocalGet(0),
                cast(class),
                LocalGet(4),
                set(class, EFFECTIVE),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                set(class, 1),
                LocalGet(0),
                cast(class),
                LocalGet(3),
                ArrayNewDefault(ints),
                LocalTee(5),
                set(class, 0),
            ]);
            begin(6, 3, c);
            c.extend([
                LocalGet(4),
                cast(profiles),
                LocalGet(6),
                ArrayGet(profiles),
                LocalSet(7),
            ]);
            nonnull(7, l, c);
            c.extend([LocalGet(5), cast(ints), LocalGet(6)]);
            rectangle::get(
                l.classes.load_builtin(Builtin::Desktop(IccProfile)),
                7,
                0,
                c,
            );
            c.push(ArraySet(ints));
            end(6, c);
            Ok(vec![INT, PAYLOAD, PAYLOAD, INT, PAYLOAD])
        }
        Op::Get => {
            rectangle::get(class, 0, 2, c);
            c.push(LocalSet(1));
            clone_array(l.classes.load(PROFILES)?, 1, 2, 3, true, c);
            c.push(LocalGet(2));
            Ok(vec![PAYLOAD, PAYLOAD, INT])
        }
        Op::Create(image) => create(class, image, ints, l, c),
        Op::Filter(image) => filter(class, image, ints, l, c),
    }
}
fn endpoints<T: Read + Seek>(class: u32, ints: u32, pair: bool, l: &mut Linker<T>, c: &mut Code) {
    rectangle::get(class, 0, 0, c);
    c.extend([
        LocalTee(CHAIN),
        cast(ints),
        ArrayLen,
        LocalTee(NUM),
        I32Const(if pair { 2 } else { 1 }),
        I32LtU,
    ]);
    reject(BAD, l, c);
    c.extend([
        LocalGet(CHAIN),
        cast(ints),
        I32Const(0),
        ArrayGet(ints),
        LocalSet(FROM),
        LocalGet(CHAIN),
        cast(ints),
        LocalGet(NUM),
        I32Const(1),
        I32Sub,
        ArrayGet(ints),
        LocalSet(TO),
    ]);
}
fn create<T: Read + Seek>(
    class: u32,
    image: bool,
    ints: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    let owner = if image { IMAGE } else { RASTER };
    if image {
        c.extend([
            LocalGet(2),
            RefIsNull,
            If(E),
            LocalGet(1),
            Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            Call(virtual_call(MODEL, "hasAlpha", "()Z", l)?),
            LocalSet(ALPHA),
        ]);
    }
    endpoints(class, ints, !image, l, c);
    if image {
        // A loaded profile may have a standard ID but its colorants and
        // tone curves belong to this particular destination.
        let profiles = l.classes.load(PROFILES)?;
        rectangle::get(class, 0, EFFECTIVE, c);
        c.extend([
            cast(profiles),
            LocalGet(NUM),
            I32Const(1),
            I32Sub,
            ArrayGet(profiles),
            LocalTee(TMP),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        rectangle::get(
            l.classes.load_builtin(PROFILE),
            TMP,
            color_space::PROFILE_DATA,
            c,
        );
        c.extend([RefIsNull, I32Eqz, If(E)]);
        let (cs, init) = crate::wasm::bytecode::collections::constructor(
            class,
            ICC,
            "(Ljava/awt/color/ICC_Profile;)V",
            l,
        )?;
        c.extend([
            StructNewDefault(cs),
            LocalTee(CHAIN),
            LocalGet(TMP),
            Call(init),
        ]);
        c.extend([
            Else,
            LocalGet(TO),
            Call(static_call(
                class,
                color_space::SPACE,
                "getInstance",
                color_space::LOOKUP,
                l,
            )?),
            LocalSet(CHAIN),
            End,
        ]);
        let (cm, init) = crate::wasm::bytecode::collections::constructor(
            class,
            Builtin::Desktop(ComponentColorModel),
            "(Ljava/awt/color/ColorSpace;ZZII)V",
            l,
        )?;
        c.extend([
            StructNewDefault(cm),
            LocalTee(2),
            LocalGet(CHAIN),
            LocalGet(ALPHA),
            LocalGet(1),
            Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            LocalTee(TMP),
            Call(virtual_call(MODEL, "isAlphaPremultiplied", "()Z", l)?),
            LocalGet(TMP),
            Call(virtual_call(MODEL, "getTransparency", "()I", l)?),
            I32Const(0),
            Call(init),
            End,
            LocalGet(2),
            RefIsNull,
            If(E),
        ]);
    }
    for (id, kind, alpha) in [
        (1000, storage::RGB8, storage::RGB8 + 1),
        // Raster allocation only needs the sample layout of the three bands.
        (1002, storage::RGB8, storage::RGB8 + 1),
        (1003, 10, storage::GRAY_ALPHA8),
        (1004, storage::LINEAR8, storage::LINEAR8 + 1),
        (1001, storage::XYZ8, storage::XYZ_ALPHA8),
    ] {
        c.extend([
            LocalGet(TO),
            I32Const(id),
            I32Eq,
            If(E),
            I32Const(alpha),
            I32Const(kind),
            LocalGet(ALPHA),
            Select,
        ]);
        image::color_model::base::defaults(c);
        c.extend([
            I32Const(0),
            StructNew(l.builtin_instance(Builtin::Desktop(ComponentColorModel))),
            LocalSet(2),
            End,
        ]);
    }
    if image {
        c.push(End);
    }
    c.extend([LocalGet(2), RefIsNull]);
    reject(Builtin::UnsupportedOperationException, l, c);
    if image {
        c.push(End);
    }
    c.push(LocalGet(2));
    for name in ["getWidth", "getHeight"] {
        c.extend([LocalGet(1), Call(virtual_call(owner, name, "()I", l)?)]);
    }
    c.extend([
        Call(virtual_call(
            MODEL,
            "createCompatibleWritableRaster",
            "(II)Ljava/awt/image/WritableRaster;",
            l,
        )?),
        LocalSet(TMP),
    ]);
    if image {
        // A custom component raster can use byte arrays and multiple banks.
        // Attach it through BufferedImage so RGB access uses its ColorModel.
        let (image_class, init) = crate::wasm::bytecode::collections::constructor(
            class,
            IMAGE,
            "(Ljava/awt/image/ColorModel;Ljava/awt/image/WritableRaster;ZLjava/util/Hashtable;)V",
            l,
        )?;
        c.extend([
            StructNewDefault(image_class),
            LocalTee(CHAIN),
            LocalGet(2),
            LocalGet(TMP),
            LocalGet(2),
            Call(virtual_call(MODEL, "isAlphaPremultiplied", "()Z", l)?),
            RefNull(NULL_REF),
            Call(init),
            LocalGet(CHAIN),
        ]);
    } else {
        c.push(LocalGet(TMP));
        for name in ["getMinX", "getMinY"] {
            c.extend([LocalGet(1), Call(virtual_call(RASTER, name, "()I", l)?)]);
        }
        c.push(Call(virtual_call(
            WRITABLE,
            "createWritableTranslatedChild",
            "(II)Ljava/awt/image/WritableRaster;",
            l,
        )?));
    }
    let mut locals = vec![INT, INT, INT, PAYLOAD, PAYLOAD, INT];
    if !image {
        locals.insert(0, PAYLOAD);
    }
    Ok(locals)
}

const SRC_VIEW: u32 = 9;
const DST_VIEW: u32 = 10;
const SRC_BITS: u32 = 11;
const DST_BITS: u32 = 12;
const IN_ROW: u32 = 13;
const OUT_ROW: u32 = 14;
const WIDE: u32 = 15;
const HIGH: u32 = 16;
const LINE: u32 = 17;
const DATA: u32 = 18;
const PLAN: u32 = 19;
const PALETTE_DEST: u32 = 20;
const SRC_PROFILE: u32 = 21;
const DST_PROFILE: u32 = 22;
fn filter<T: Read + Seek>(
    class: u32,
    image: bool,
    ints: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    if image {
        // Indexed pixels carry palette entries, not component samples.
        c.extend([
            LocalGet(1),
            Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            LocalTee(TMP),
            RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::Desktop(IndexColorModel)),
            )),
            If(E),
            LocalGet(TMP),
            LocalGet(1),
            Call(virtual_call(IMAGE, "getRaster", GET_RASTER, l)?),
            I32Const(1),
            Call(virtual_call(
                Builtin::Desktop(IndexColorModel),
                "convertToIntDiscrete",
                "(Ljava/awt/image/Raster;Z)Ljava/awt/image/BufferedImage;",
                l,
            )?),
            LocalSet(1),
            End,
        ]);
        // Palette indices are not ICC components. Convert to the last
        // requested space first, then composite into the original image.
        c.extend([
            LocalGet(2),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(2),
            Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            RefTestNonNull(HeapType::Concrete(
                l.classes.load_builtin(Builtin::Desktop(IndexColorModel)),
            )),
            If(E),
            LocalGet(2),
            LocalSet(PALETTE_DEST),
        ]);
        // Check the supplied image before replacing it with a temporary of source size.
        for name in ["getWidth", "getHeight"] {
            let get = virtual_call(IMAGE, name, "()I", l)?;
            c.extend([LocalGet(1), Call(get), LocalGet(2), Call(get), I32Ne]);
            reject(BAD, l, c);
        }
        c.extend([
            RefNull(NULL_REF),
            LocalSet(2),
            End,
            End,
        ]);
        rectangle::get(class, 0, 0, c);
        c.push(LocalSet(CHAIN));
    } else {
        endpoints(class, ints, true, l, c);
    }
    c.extend([LocalGet(2), RefIsNull, If(E), LocalGet(0), LocalGet(1)]);
    if image {
        c.extend([
            // With no explicit profiles, use the palette's sRGB space for
            // the intermediate image. A missing destination still needs a profile.
            LocalGet(PALETTE_DEST),
            RefIsNull,
            I32Eqz,
            LocalGet(CHAIN),
            cast(ints),
            ArrayLen,
            I32Eqz,
            I32And,
            If(E),
            Call(static_call(class, MODEL, "getRGBdefault", GET_MODEL, l)?),
            LocalSet(2),
            End,
            LocalGet(2),
            Call(virtual_call(
                OP,
                "createCompatibleDestImage",
                CREATE_IMAGE,
                l,
            )?),
        ]);
    } else {
        c.push(Call(virtual_call(
            OP,
            "createCompatibleDestRaster",
            CREATE,
            l,
        )?));
    }
    c.extend([LocalSet(2), End]);
    // The first and last entries are the image endpoints. The middle
    // entries retain all profiles specified on the operator.
    let arrays = l.classes.load("[[B")?;
    let profiles = l.classes.load(PROFILES)?;
    c.extend([
        LocalGet(CHAIN),
        cast(ints),
        ArrayLen,
        LocalTee(NUM),
        I32Const(2),
        I32Add,
        ArrayNewDefault(arrays),
        LocalSet(DATA),
    ]);
    begin(LINE, NUM, c);
    rectangle::get(class, 0, EFFECTIVE, c);
    c.extend([
        cast(profiles),
        LocalGet(LINE),
        ArrayGet(profiles),
        LocalTee(TMP),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(DATA),
        cast(arrays),
        LocalGet(LINE),
        I32Const(1),
        I32Add,
    ]);
    rectangle::get(
        l.classes.load_builtin(PROFILE),
        TMP,
        color_space::PROFILE_DATA,
        c,
    );
    c.extend([ArraySet(arrays), End]);
    end(LINE, c);
    for (obj, view, bits, space, shift) in [
        (1, SRC_VIEW, SRC_BITS, FROM, 0),
        (2, DST_VIEW, DST_BITS, TO, 2),
    ] {
        if image {
            c.extend([
                LocalGet(obj),
                Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
                LocalSet(TMP),
            ]);
            for (name, bit) in [("hasAlpha", 0), ("isAlphaPremultiplied", 1)] {
                c.extend([
                    LocalGet(ALPHA),
                    LocalGet(TMP),
                    Call(virtual_call(MODEL, name, "()Z", l)?),
                    I32Const(shift + bit),
                    I32Shl,
                    I32Or,
                    LocalSet(ALPHA),
                ]);
            }
            c.extend([
                LocalGet(TMP),
                Call(virtual_call(
                    MODEL,
                    "getColorSpace",
                    "()Ljava/awt/color/ColorSpace;",
                    l,
                )?),
                LocalSet(TMP),
            ]);
            rectangle::get(l.classes.load_builtin(color_space::SPACE), TMP, 0, c);
            c.extend([
                LocalSet(space),
                LocalGet(TMP),
                RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(ICC))),
                If(E),
                LocalGet(TMP),
                Call(virtual_call(
                    ICC,
                    "getProfile",
                    "()Ljava/awt/color/ICC_Profile;",
                    l,
                )?),
                LocalSet(if obj == 1 { SRC_PROFILE } else { DST_PROFILE }),
                LocalGet(DATA),
                cast(arrays),
            ]);
            if obj == 1 {
                c.push(I32Const(0));
            } else {
                c.extend([LocalGet(NUM), I32Const(1), I32Add]);
            }
            rectangle::get(
                l.classes.load_builtin(PROFILE),
                if obj == 1 { SRC_PROFILE } else { DST_PROFILE },
                color_space::PROFILE_DATA,
                c,
            );
            c.extend([
                ArraySet(arrays),
                End,
                LocalGet(obj),
                Call(virtual_call(IMAGE, "getRaster", GET_RASTER, l)?),
            ]);
        } else {
            c.extend([LocalGet(DATA), cast(arrays)]);
            if obj == 1 {
                c.push(I32Const(0));
            } else {
                c.extend([LocalGet(NUM), I32Const(1), I32Add]);
            }
            c.extend([
                LocalGet(DATA),
                cast(arrays),
                if obj == 1 { I32Const(1) } else { LocalGet(NUM) },
                ArrayGet(arrays),
                ArraySet(arrays),
            ]);
            c.push(LocalGet(obj));
        }
        c.extend([
            LocalTee(view),
            Call(virtual_call(
                RASTER,
                "getSampleModel",
                "()Ljava/awt/image/SampleModel;",
                l,
            )?),
            Call(virtual_call(
                Builtin::Desktop(SampleModel),
                "getSampleSize",
                "()[I",
                l,
            )?),
            LocalSet(bits),
        ]);
    }
    for (name, slot) in [("getWidth", WIDE), ("getHeight", HIGH)] {
        let get = virtual_call(RASTER, name, "()I", l)?;
        c.extend([
            LocalGet(SRC_VIEW),
            Call(get),
            LocalTee(slot),
            LocalGet(DST_VIEW),
            Call(get),
            I32Ne,
        ]);
        reject(BAD, l, c);
    }
    if image {
        // An identity ICC chain is a Java2D source-over draw. Profile IDs
        // alone cannot distinguish an edited copy from the original.
        c.extend([
            Block(E),
            Block(E),
            LocalGet(SRC_PROFILE),
            RefIsNull,
            BrIf(0),
            LocalGet(SRC_PROFILE),
            LocalGet(DST_PROFILE),
            RefEq,
            I32Eqz,
            BrIf(0),
        ]);
        begin(LINE, NUM, c);
        rectangle::get(class, 0, EFFECTIVE, c);
        c.extend([
            cast(profiles),
            LocalGet(LINE),
            ArrayGet(profiles),
            LocalGet(SRC_PROFILE),
            RefEq,
            I32Eqz,
            BrIf(2),
        ]);
        end(LINE, c);
        draw_image(1, 2, l, c)?;
        c.extend([Br(1), End]);
    }
    c.extend([
        LocalGet(WIDE),
        LocalGet(DST_BITS),
        cast(ints),
        ArrayLen,
        I32Mul,
        ArrayNewDefault(ints),
        LocalSet(OUT_ROW),
    ]);
    for arg in [SRC_BITS, DST_BITS, CHAIN] {
        c.extend([LocalGet(arg), cast(ints)]);
    }
    c.extend([
        LocalGet(DATA),
        cast(arrays),
        LocalGet(FROM),
        LocalGet(TO),
        LocalGet(ALPHA),
        Call(l.import(Import::ImageIccPlan)),
        LocalTee(PLAN),
        RefIsNull,
    ]);
    reject(BAD, l, c);
    begin(LINE, HIGH, c);
    for (view, row) in [(SRC_VIEW, IN_ROW), (DST_VIEW, OUT_ROW)] {
        c.extend([
            LocalGet(view),
            LocalGet(view),
            Call(virtual_call(RASTER, "getMinX", "()I", l)?),
            LocalGet(view),
            Call(virtual_call(RASTER, "getMinY", "()I", l)?),
            LocalGet(LINE),
            I32Add,
            LocalGet(WIDE),
            I32Const(1),
            LocalGet(row),
        ]);
        if view == SRC_VIEW {
            c.extend([
                Call(virtual_call(RASTER, "getPixels", "(IIII[I)[I", l)?),
                LocalSet(IN_ROW),
            ]);
            for arg in [IN_ROW, OUT_ROW] {
                c.extend([LocalGet(arg), cast(ints)]);
            }
            c.extend([
                LocalGet(PLAN),
                RefAsNonNull,
                Call(l.import(Import::ImageIccRow)),
                I32Eqz,
            ]);
            reject(BAD, l, c);
        } else {
            c.push(Call(virtual_call(WRITABLE, "setPixels", "(IIII[I)V", l)?));
        }
    }
    end(LINE, c);
    if image {
        c.push(End);
        c.extend([LocalGet(PALETTE_DEST), RefIsNull, I32Eqz, If(E)]);
        draw_image(2, PALETTE_DEST, l, c)?;
        c.extend([LocalGet(PALETTE_DEST), Return, End]);
    }
    c.push(LocalGet(2));
    Ok(vec![
        INT,
        INT,
        INT,
        PAYLOAD,
        PAYLOAD,
        INT,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        INT,
        INT,
        INT,
        PAYLOAD,
        ValType::Ref(wasm_encoder::RefType::EXTERNREF),
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn draw_image<T: Read + Seek>(src: u32, dst: u32, l: &mut Linker<T>, c: &mut Code) -> Result<()> {
    let graphics = Builtin::Desktop(Graphics);
    c.extend([
        LocalGet(dst),
        Call(virtual_call(
            IMAGE,
            "createGraphics",
            "()Ljava/awt/Graphics2D;",
            l,
        )?),
        LocalTee(TMP),
        LocalGet(src),
        I32Const(0),
        I32Const(0),
        RefNull(NULL_REF),
        Call(virtual_call(
            graphics,
            "drawImage",
            "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)Z",
            l,
        )?),
        Drop,
        LocalGet(TMP),
        Call(virtual_call(graphics, "dispose", "()V", l)?),
    ]);
    Ok(())
}
