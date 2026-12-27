//! Porter-Duff and bitwise XOR compositing for graphics and raster contexts.
use super::*;
use crate::wasm::bytecode::{
    NIL,
    documents::{field, nonnull},
};
pub(in crate::wasm::bytecode) const CLASS: Builtin = Builtin::Desktop(AlphaComposite);
// Ordered by the public rule number, starting at CLEAR = 1.
pub(in crate::wasm::bytecode) const NAMES: &[&str] = &[
    "Clear", "Src", "SrcOver", "DstOver", "SrcIn", "DstIn", "SrcOut", "DstOut", "Dst", "SrcAtop",
    "DstAtop", "Xor",
];
const RULE: &str = "(I)Ljava/awt/AlphaComposite;";
const FULL: &str = "(IF)Ljava/awt/AlphaComposite;";
const MODEL: Builtin = Builtin::Desktop(ColorModel);
const RASTER: Builtin = Builtin::Desktop(Raster);
const WRITABLE: Builtin = Builtin::Desktop(WritableRaster);
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Instance(bool),
    Derive(bool),
    Get(u32),
    Hash,
    Equals,
    Context,
    Compose,
    Dispose,
}

fn reject<R: Read + Seek>(ty: Builtin, msg: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Empty));
    exceptions::throw_new_with_message(l.exception(ty), literal(msg, l), c);
    c.push(W::End);
}

impl Method {
    runtime_methods! {
       [pub(super) fn] class,name,descriptor=>Self;
       (AlphaComposite,"getInstance",RULE)=>Self::Instance(false),
       (AlphaComposite,"getInstance",FULL)=>Self::Instance(true),
       (AlphaComposite,"derive",RULE)=>Self::Derive(false),
       (AlphaComposite,"derive","(F)Ljava/awt/AlphaComposite;")=>Self::Derive(true),
       (AlphaComposite,"getAlpha","()F")=>Self::Get(1),
       (AlphaComposite,"getRule","()I")=>Self::Get(0),
       (AlphaComposite,"hashCode","()I")=>Self::Hash,
       (AlphaComposite,"equals","(Ljava/lang/Object;)Z")=>Self::Equals,
       (AlphaComposite,"createContext","(Ljava/awt/image/ColorModel;Ljava/awt/image/ColorModel;Ljava/awt/RenderingHints;)Ljava/awt/CompositeContext;")=>Self::Context,
       (XorComposite,"createContext","(Ljava/awt/image/ColorModel;Ljava/awt/image/ColorModel;Ljava/awt/RenderingHints;)Ljava/awt/CompositeContext;")=>Self::Context,
       (AlphaContext,"dispose","()V")=>Self::Dispose,
       (AlphaContext,"compose","(Ljava/awt/image/Raster;Ljava/awt/image/Raster;Ljava/awt/image/WritableRaster;)V")=>Self::Compose,
    }
    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::Instance(_)) {
            PUBLIC | STATIC
        } else {
            PUBLIC
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use W::*;
        match self {
            Self::Get(i) => field(class, i, 0, c),
            Self::Hash => {
                field(class, 1, 0, c);
                c.extend([I32ReinterpretF32, I32Const(31), I32Mul]);
                field(class, 0, 0, c);
                c.push(I32Add);
            }
            Self::Equals => {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(class)),
                    I32Eqz,
                    If(BlockType::Empty),
                    I32Const(0),
                    Return,
                    End,
                ]);
                for i in 0..2 {
                    field(class, i, 0, c);
                    field(class, i, 1, c);
                    c.push(if i == 0 { I32Eq } else { F32Eq });
                }
                c.push(I32And);
            }
            Self::Instance(false) => {
                c.push(Call(l.initialize(class)));
                for (i, &name) in NAMES.iter().enumerate() {
                    c.extend([
                        LocalGet(0),
                        I32Const(i as i32 + 1),
                        I32Eq,
                        If(BlockType::Empty),
                        GlobalGet(l.object_constant(CLASS, name).index),
                        Return,
                        End,
                    ]);
                }
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal("unknown composite rule", l),
                    c,
                );
            }
            Self::Instance(true) => {
                c.extend([LocalGet(0), I32Const(1), I32Sub, I32Const(12), I32GeU]);
                reject(
                    Builtin::IllegalArgumentException,
                    "unknown composite rule",
                    l,
                    c,
                );
                c.extend([
                    LocalGet(1),
                    F32Const(0f32.into()),
                    F32Ge,
                    LocalGet(1),
                    F32Const(1f32.into()),
                    F32Le,
                    I32And,
                    I32Eqz,
                ]);
                reject(
                    Builtin::IllegalArgumentException,
                    "alpha value out of range",
                    l,
                    c,
                );
                c.extend([
                    LocalGet(1),
                    F32Const(1f32.into()),
                    F32Eq,
                    If(BlockType::Empty),
                    LocalGet(0),
                    Call(static_call(class, CLASS, "getInstance", RULE, l)?),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    StructNew(l.builtin_instance(CLASS)),
                ]);
            }
            Self::Derive(alpha) => {
                field(class, alpha as u32, 0, c);
                c.extend([
                    LocalGet(1),
                    if alpha { F32Eq } else { I32Eq },
                    If(BlockType::Empty),
                    LocalGet(0),
                    Return,
                    End,
                ]);
                if alpha {
                    field(class, 0, 0, c);
                    c.push(LocalGet(1));
                } else {
                    c.push(LocalGet(1));
                    field(class, 1, 0, c);
                }
                c.push(Call(static_call(class, CLASS, "getInstance", FULL, l)?));
            }
            Self::Context => {
                for (i, msg) in [
                    (1, "Source color model cannot be null"),
                    (2, "Destination color model cannot be null"),
                ] {
                    c.extend([LocalGet(i), RefIsNull]);
                    reject(Builtin::NullPointerException, msg, l, c);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    StructNew(l.builtin_instance(Builtin::Desktop(AlphaContext))),
                ]);
            }
            Self::Compose => return compose(class, l, c),
            Self::Dispose => {}
        }
        Ok(vec![])
    }
}

fn compose<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use W::*;
    const X: u32 = 4;
    const Y: u32 = 5;
    const WIDTH: u32 = 6;
    const HEIGHT: u32 = 7;
    const SRC: u32 = 8;
    const DST: u32 = 9;
    const SA: u32 = 10;
    const DA: u32 = 11;
    const RULE_ID: u32 = 12;
    const EXTRA: u32 = 13;
    const FS: u32 = 14;
    const FD: u32 = 15;
    const A: u32 = 16;
    const RGB: u32 = 17;
    // Each raster has its own coordinate system. Cache origins outside the pixel loop.
    const SX: u32 = 18;
    const SY: u32 = 19;
    const DX: u32 = 20;
    const DY: u32 = 21;
    const OX: u32 = 22;
    const OY: u32 = 23;
    for (i, x, y) in [(1, SX, SY), (2, DX, DY), (3, OX, OY)] {
        nonnull(i, l, c);
        for (method, slot) in [("getMinX", x), ("getMinY", y)] {
            c.extend([
                LocalGet(i),
                Call(virtual_call(RASTER, method, "()I", l)?),
                LocalSet(slot),
            ]);
        }
    }
    // Preserve destination pixels outside the source without overwriting an
    // in-place source before the blend reads it.
    c.extend([
        LocalGet(1),
        LocalGet(3),
        RefEq,
        LocalGet(2),
        LocalGet(3),
        RefEq,
        I32Or,
        I32Eqz,
        If(BlockType::Empty),
        LocalGet(3),
        LocalGet(OX),
        LocalGet(DX),
        I32Sub,
        LocalGet(OY),
        LocalGet(DY),
        I32Sub,
        LocalGet(2),
        Call(virtual_call(
            WRITABLE,
            "setDataElements",
            "(IILjava/awt/image/Raster;)V",
            l,
        )?),
        End,
    ]);
    for (method, slot) in [("getWidth", WIDTH), ("getHeight", HEIGHT)] {
        let get = virtual_call(RASTER, method, "()I", l)?;
        c.extend([
            LocalGet(1),
            Call(get),
            LocalSet(slot),
            LocalGet(2),
            Call(get),
            LocalGet(slot),
            I32LtS,
            If(BlockType::Empty),
            LocalGet(2),
            Call(get),
            LocalSet(slot),
            End,
        ]);
    }
    let xor = l.classes.load_builtin(Builtin::Desktop(XorComposite));
    field(class, 0, 0, c);
    c.extend([
        RefTestNonNull(HeapType::Concrete(xor)),
        If(BlockType::Empty),
    ]);
    field(class, 0, 0, c);
    c.extend([
        RefCastNonNull(HeapType::Concrete(xor)),
        StructGet { struct_type_index: xor, field_index: 0 },
        I32Const(XOR_IMAGE),
        I32Or,
        LocalSet(RULE_ID),
        I32Const(255),
        LocalSet(EXTRA),
        Else,
    ]);
    field(class, 0, 0, c);
    c.extend([
        Call(virtual_call(CLASS, "getRule", "()I", l)?),
        LocalSet(RULE_ID),
    ]);
    field(class, 0, 0, c);
    c.extend([
        Call(virtual_call(CLASS, "getAlpha", "()F", l)?),
        F32Const(255f32.into()),
        F32Mul,
        F32Const(0.5f32.into()),
        F32Add,
        I32TruncF32S,
        LocalSet(EXTRA),
        End,
    ]);
    c.extend([
        Loop(BlockType::Empty),
        I32Const(0),
        LocalSet(X),
        Loop(BlockType::Empty),
    ]);
    for (i, pixel, alpha, x, y) in [(1, SRC, SA, SX, SY), (2, DST, DA, DX, DY)] {
        field(class, i, 0, c);
        c.extend([
            LocalGet(i),
            LocalGet(X),
            LocalGet(x),
            I32Add,
            LocalGet(Y),
            LocalGet(y),
            I32Add,
            NIL,
            Call(virtual_call(
                RASTER,
                "getDataElements",
                "(IILjava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            Call(virtual_call(MODEL, "getRGB", "(Ljava/lang/Object;)I", l)?),
            LocalTee(pixel),
            I32Const(24),
            I32ShrU,
        ]);
        if i == 1 {
            c.push(LocalGet(EXTRA));
            mul255(c);
        }
        c.push(LocalSet(alpha));
    }
    blend([SRC, DST, SA, DA, RULE_ID, EXTRA, FS, FD, A, RGB], None, c);
    c.extend([
        LocalGet(3),
        LocalGet(X),
        LocalGet(OX),
        I32Add,
        LocalGet(Y),
        LocalGet(OY),
        I32Add,
    ]);
    field(class, 2, 0, c);
    c.extend([
        LocalGet(RGB),
        NIL,
        Call(virtual_call(
            MODEL,
            "getDataElements",
            "(ILjava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        Call(virtual_call(
            WRITABLE,
            "setDataElements",
            "(IILjava/lang/Object;)V",
            l,
        )?),
    ]);
    for (i, limit) in [(X, WIDTH), (Y, HEIGHT)] {
        c.extend([
            LocalGet(i),
            I32Const(1),
            I32Add,
            LocalTee(i),
            LocalGet(limit),
            I32LtU,
            BrIf(0),
            End,
        ]);
    }
    Ok(vec![ValType::I32; 20])
}

// Graphics.setXORMode is a reversible bitwise operation, distinct from
// AlphaComposite.XOR. The sign bit marks this mode and the low bits carry RGB.
pub(super) const XOR_IMAGE: i32 = 1 << 30;

pub(super) fn blend(
    slots: [u32; 10],
    coverage: Option<u32>,
    c: &mut Vec<W<'static>>,
) {
    use W::*;
    let [src, dst, _, _, mode, _, _, _, _, rgb] = slots;
    c.extend([
        LocalGet(mode),
        I32Const(0),
        I32LtS,
        If(BlockType::Empty),
        LocalGet(dst),
        LocalGet(src),
        LocalGet(mode),
        I32Xor,
        I32Const(0xffffff),
        I32And,
        I32Xor,
        LocalGet(dst),
        LocalGet(mode),
        I32Const(XOR_IMAGE),
        I32And,
        I32Eqz,
        LocalGet(src),
        I32Const(0),
        I32LtS,
        I32Or,
        Select,
        LocalSet(rgb),
        Else,
    ]);
    porter_duff(slots, coverage, c);
    c.push(End);
}

fn porter_duff(
    [src, dst, sa, da, rule_id, extra, fs, fd, a, rgb]: [u32; 10],
    coverage: Option<u32>,
    c: &mut Vec<W<'static>>,
) {
    use W::*;
    // Each rule selects zero, one, the other alpha, or its complement.
    for (slot, own, other, one, direct, inverse) in [
        (fs, sa, da, &[2, 3][..], &[5, 10][..], &[4, 7, 11, 12][..]),
        (fd, da, sa, &[4, 9][..], &[6, 11][..], &[3, 8, 10, 12][..]),
    ] {
        c.extend([I32Const(0), LocalSet(slot)]);
        for (kind, rules) in [one, direct, inverse].iter().enumerate() {
            for (j, &id) in rules.iter().enumerate() {
                c.extend([LocalGet(rule_id), I32Const(id), I32Eq]);
                if j != 0 {
                    c.push(I32Or);
                }
            }
            c.extend([If(BlockType::Empty), LocalGet(own)]);
            if kind != 0 {
                if kind == 1 {
                    c.push(LocalGet(other));
                } else {
                    c.extend([I32Const(255), LocalGet(other), I32Sub]);
                }
                mul255(c);
            }
            c.extend([LocalSet(slot), End]);
        }
    }
    // Interpolate the premultiplied result with the original destination.
    // Compute the removed destination weight once to avoid double rounding.
    if let Some(mask) = coverage {
        c.extend([LocalGet(fs), LocalGet(mask)]);
        mul255(c);
        c.extend([
            LocalSet(fs),
            LocalGet(da),
            LocalGet(da),
            LocalGet(fd),
            I32Sub,
            LocalGet(mask),
        ]);
        mul255(c);
        c.extend([I32Sub, LocalSet(fd)]);
    }
    c.extend([
        LocalGet(fs),
        LocalGet(fd),
        I32Add,
        LocalTee(a),
        I32Const(24),
        I32Shl,
        LocalSet(rgb),
        LocalGet(a),
        If(BlockType::Empty),
    ]);
    for shift in [16, 8, 0] {
        c.push(LocalGet(rgb));
        for (pixel, weight) in [(src, fs), (dst, fd)] {
            c.extend([
                LocalGet(pixel),
                I32Const(shift),
                I32ShrU,
                I32Const(255),
                I32And,
                LocalGet(weight),
            ]);
            mul255(c);
        }
        c.extend([
            I32Add,
            I32Const(255),
            I32Mul,
            LocalGet(a),
            I32Const(1),
            I32ShrU,
            I32Add,
            LocalGet(a),
            I32DivU,
            I32Const(shift),
            I32Shl,
            I32Or,
            LocalSet(rgb),
        ]);
    }
    c.push(End);
    // Preserve unassociated RGB exactly on straight copies.
    for (rule, pixel) in [(2, src), (9, dst)] {
        c.extend([LocalGet(rule_id), I32Const(rule), I32Eq]);
        if rule == 2 {
            c.extend([LocalGet(extra), I32Const(255), I32Eq, I32And]);
            if let Some(mask) = coverage {
                c.extend([LocalGet(mask), I32Const(255), I32Eq, I32And]);
            }
        }
        c.extend([If(BlockType::Empty), LocalGet(pixel), LocalSet(rgb), End]);
    }
}

pub(super) fn mul255(c: &mut Vec<W<'static>>) {
    c.extend([
        W::I32Mul,
        W::I32Const(127),
        W::I32Add,
        W::I32Const(255),
        W::I32DivU,
    ]);
}
