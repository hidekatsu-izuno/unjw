//! Resolve inherited AWT styles against the current tree, including after
//! reparenting. An explicit null restores inheritance.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{arrays::ARRAY_HEAP, documents::nonnull},
};
use W::*;
const E: BlockType = BlockType::Empty;
const REF: BlockType = BlockType::Result(PAYLOAD);
const FACE: Builtin = Builtin::Desktop(Font);
const FM: Builtin = Builtin::Desktop(FontMetrics);
pub(super) const FG: u32 = 64;
pub(super) const BG: u32 = 65;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Get(u32),
    IsSet(u32),
    Advance,
    Line(u32),
    Widths,
}

fn resolve<R: Read + Seek>(
    class: u32,
    node: u32,
    scratch: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    if slot == BG {
        let text = l.classes.load_builtin(Builtin::Desktop(TextComponent));
        c.extend([LocalGet(node), RefTestNonNull(HeapType::Concrete(text)), If(BlockType::Result(ValType::I32))]);
        field(text, editor::READ_ONLY, node, c);
        field(text, editor::BACKGROUND_SET, node, c);
        c.extend([I32Eqz, I32And, Else, I32Const(0), End, If(REF)]);
        let system = Builtin::Desktop(SystemColor);
        let ty = l.classes.load_builtin(system);
        c.extend([Call(l.initialize(ty)), GlobalGet(l.object_constant(system, "control").index), Else]);
    }
    c.extend([LocalGet(node), LocalSet(scratch), Block(REF), Loop(E)]);
    field(class, slot, scratch, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    field(class, slot, scratch, c);
    c.extend([Br(2), End]);
    field(class, PARENT, scratch, c);
    c.extend([LocalTee(scratch), RefIsNull, I32Eqz, BrIf(0), End, NIL, End]);
    if slot == BG {
        c.push(End);
    }
}

// Both messages use the same CSS font description. Keep a tab in the font
// name from being mistaken for the start of the text to measure.
fn spec<R: Read + Seek>(
    font: u32,
    scratch: u32,
    number: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let float = static_call(
        l.classes.load_builtin(FACE),
        Builtin::String,
        "valueOf",
        "(F)Ljava/lang/String;",
        l,
    )?;
    use crate::wasm::archive_runtime::font_features::*;
    let caption_flags =
        KERNING | LIGATURES | STRIKE | (7 << UNDERLINE_SHIFT) | (7 << IM_UNDERLINE_SHIFT);
    // Tracking in ems and caption flags share the style field so font names
    // and arbitrary text (including tabs) keep their existing positions.
    c.extend([
        LocalGet(font),
        Call(virtual_call(FACE, "getStyle", "()I", l)?),
        Call(number),
        LocalGet(font),
        Call(virtual_call(FACE, "hasLayoutAttributes", "()Z", l)?),
        If(REF),
        literal(",", l),
    ]);
    super::super::font::tracking(font, scratch, l, c)?;
    c.extend([Call(float), literal(",", l)]);
    super::super::font::features(font, scratch, l, c)?;
    c.extend([
        I32Const(caption_flags),
        I32And,
        Call(number),
        Call(l.concatenate_strings(4)),
        Else,
        literal("", l),
        End,
        literal("\t", l),
        LocalGet(font),
        Call(virtual_call(FACE, "getSize2D", "()F", l)?),
        Call(float),
        literal("\t", l),
        LocalGet(font),
        Call(virtual_call(FACE, "getName", STRING, l)?),
        I32Const(9),
        I32Const(32),
        Call(virtual_call(
            Builtin::String,
            "replace",
            "(CC)Ljava/lang/String;",
            l,
        )?),
        Call(l.concatenate_strings(6)),
    ]);
    Ok(())
}

// Append the six Java2D coefficients only for transformed fonts. The
// browser applies them to the text, leaving the control and hit area intact.
fn appearance_matrix<R: Read + Seek>(
    font: u32,
    scratch: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let tx = l.classes.load_builtin(Builtin::Desktop(AffineTransform));
    let number = static_call(
        l.classes.load_builtin(FACE),
        Builtin::String,
        "valueOf",
        "(D)Ljava/lang/String;",
        l,
    )?;
    c.extend([
        LocalGet(font),
        Call(virtual_call(FACE, "isTransformed", "()Z", l)?),
        If(REF),
        LocalGet(font),
        Call(virtual_call(
            FACE,
            "getTransform",
            "()Ljava/awt/geom/AffineTransform;",
            l,
        )?),
        LocalSet(scratch),
    ]);
    for slot in 0..6 {
        c.push(literal("\t", l));
        field(tx, slot, scratch, c);
        c.push(Call(number));
    }
    c.extend([
        Call(l.concatenate_strings(12)),
        Else,
        literal("", l),
        End,
        Call(l.concatenate_strings(2)),
    ]);
    Ok(())
}

// The HTML client reports untransformed CSS measurements in 1/64 px
// for transformed fonts. Round once, after projection onto the baseline.
struct Projection {
    width: u32,
    height: u32,
    shift: u32,
    script: u32,
    width_sq: u32,
}
impl Projection {
    fn new(locals: &mut Vec<ValType>, text: bool) -> Self {
        let width = locals.len() as u32 + 1 + u32::from(text);
        locals.extend([
            ValType::F64,
            ValType::F64,
            ValType::F64,
            ValType::I32,
            ValType::F64,
        ]);
        Self {
            width,
            height: width + 1,
            shift: width + 2,
            script: width + 3,
            width_sq: width + 4,
        }
    }

    fn request<R: Read + Seek>(
        &self,
        font: u32,
        scratch: u32,
        widths: bool,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        c.extend([
            LocalGet(font),
            Call(virtual_call(FACE, "isTransformed", "()Z", l)?),
            If(REF),
        ]);
        super::super::font::matrix_fields(font, scratch, false, l, c)?;
        // The translation affects line metrics only for superscript and subscript.
        c.extend([
            LocalSet(self.script),
            F64Const(0.0.into()),
            LocalGet(self.script),
            Select,
            LocalSet(self.shift),
            Drop,
            F64Const(64.0.into()),
            F64Div,
            LocalSet(self.height),
            Drop,
            LocalTee(self.width_sq),
            LocalGet(self.width_sq),
            F64Mul,
            LocalSet(self.width_sq),
            LocalTee(self.width),
            LocalGet(self.width),
            F64Mul,
            LocalGet(self.width_sq),
            F64Add,
            F64Sqrt,
            F64Const(64.0.into()),
            F64Div,
            LocalSet(self.width),
            literal(
                if widths {
                    "metrics\twidths64\t"
                } else {
                    "metrics\ttext64\t"
                },
                l,
            ),
            Else,
            F64Const(1.0.into()),
            LocalSet(self.width),
            F64Const(1.0.into()),
            LocalSet(self.height),
            literal(
                if widths {
                    "metrics\twidths\t"
                } else {
                    "metrics\ttext\t"
                },
                l,
            ),
            End,
        ]);
        Ok(())
    }

    fn pixels(&self, slot: u32, c: &mut Vec<W<'static>>) {
        c.extend([
            F64ConvertI32S,
            LocalGet(if slot == 4 { self.width } else { self.height }),
            F64Mul,
        ]);
        if slot != 4 {
            c.extend([
                LocalGet(self.shift),
                if slot == 1 { F64Sub } else { F64Add },
            ]);
        }
        c.extend([F64Const(0.5.into()), F64Add, F64Floor, I32TruncSatF64S]);
    }
}

// Solid paints retain the original signed ARGB encoding. A two-stop
// gradient carries its endpoints in the caption's local user coordinates.
fn caption_paint<R: Read + Seek>(
    local: u32,
    number: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let color = l.classes.load_builtin(Builtin::Desktop(Color));
    let gradient = l.classes.load_builtin(Builtin::Desktop(GradientPaint));
    let rgb = virtual_call(Builtin::Desktop(Color), "getRGB", "()I", l)?;
    let coordinate = static_call(
        gradient,
        Builtin::String,
        "valueOf",
        "(D)Ljava/lang/String;",
        l,
    )?;
    c.extend([
        LocalGet(local),
        RefTestNonNull(HeapType::Concrete(color)),
        If(REF),
        LocalGet(local),
        Call(rgb),
        Call(number),
        Else,
        LocalGet(local),
        RefTestNonNull(HeapType::Concrete(gradient)),
        If(REF),
        literal("g", l),
    ]);
    for slot in 0..=6 {
        c.push(literal(",", l));
        field(gradient, slot, local, c);
        match slot {
            0..=3 => c.push(Call(coordinate)),
            4 | 5 => c.extend([Call(rgb), Call(number)]),
            _ => c.push(Call(number)),
        }
    }
    c.extend([
        Call(l.concatenate_strings(15)),
        Else,
        literal("", l),
        End,
        End,
    ]);
    Ok(())
}

// Send a snapshot before the appearance row. BufferedImage.getRGB converts
// subimages, indexed colors and premultiplied pixels to packed ARGB.
struct CaptionPaint {
    node: u32,
    image: u32,
    width: u32,
    number: u32,
    to_chars: u32,
    exchange: u32,
}

impl CaptionPaint {
    fn send<R: Read + Seek>(
        &self,
        paint: u32,
        role: i32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let multi = l
            .classes
            .load_builtin(Builtin::Desktop(MultipleGradientPaint));
        c.extend([
            LocalGet(paint),
            RefTestNonNull(HeapType::Concrete(multi)),
            If(E),
            literal("gradient\t", l),
        ]);
        field(l.classes.load_builtin(COMPONENT), ID, self.node, c);
        c.extend([
            Call(self.number),
            literal("\t", l),
            I32Const(role),
            Call(self.number),
            Call(l.concatenate_strings(4)),
        ]);
        super::super::gradient::caption(paint, self.image, self.number, self.to_chars, l, c)?;
        c.extend([Call(self.exchange), Drop, End]);

        let texture = l.classes.load_builtin(Builtin::Desktop(TexturePaint));
        let image = Builtin::Desktop(BufferedImage);
        let coordinate = static_call(
            texture,
            Builtin::String,
            "valueOf",
            "(D)Ljava/lang/String;",
            l,
        )?;
        let height = self.width + 1;
        c.extend([
            LocalGet(paint),
            RefTestNonNull(HeapType::Concrete(texture)),
            If(E),
        ]);
        field(texture, 4, paint, c);
        c.push(LocalSet(self.image));
        for (name, dim) in [("getWidth", self.width), ("getHeight", height)] {
            c.extend([
                LocalGet(self.image),
                Call(virtual_call(image, name, "()I", l)?),
                LocalSet(dim),
            ]);
        }
        // Match the browser canvas limit before allocating the pixel copy.
        for dim in [self.width, height] {
            c.extend([LocalGet(dim), I32Const(1), I32Sub, I32Const(4096), I32LtU]);
        }
        c.extend([I32And, If(E), literal("tile\t", l)]);
        field(l.classes.load_builtin(COMPONENT), ID, self.node, c);
        c.push(Call(self.number));
        for value in [I32Const(role), LocalGet(self.width), LocalGet(height)] {
            c.extend([literal("\t", l), value, Call(self.number)]);
        }
        for slot in 0..4 {
            c.push(literal("\t", l));
            field(texture, slot, paint, c);
            c.push(Call(coordinate));
        }
        c.extend([
            Call(l.concatenate_strings(16)),
            Call(self.to_chars),
            RefCastNonNull(ARRAY_HEAP),
            LocalGet(self.image),
            I32Const(0),
            I32Const(0),
            LocalGet(self.width),
            LocalGet(height),
            NIL,
            I32Const(0),
            LocalGet(self.width),
            Call(virtual_call(image, "getRGB", "(IIII[III)[I", l)?),
            RefCastNonNull(ARRAY_HEAP),
            RefNull(ARRAY_HEAP),
            Call(self.exchange),
            Drop,
            End,
            End,
        ]);
        Ok(())
    }
}

pub(super) fn render<R: Read + Seek>(
    node: u32,
    tmp: u32,
    number: u32,
    to_chars: u32,
    exchange: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = l.classes.load_builtin(COMPONENT);
    let (fg, bg, cursor, font) = (tmp, tmp + 1, tmp + 2, tmp + 3);
    c.push(I32Const(0));
    for (slot, local) in [(FG, fg), (BG, bg), (drag::CURSOR, cursor), (FONT, font)] {
        resolve(class, node, local, slot, l, c);
        c.extend([LocalTee(local), RefIsNull, I32Eqz, I32Or]);
    }
    c.extend([If(E), literal("appearance\t", l)]);
    field(class, ID, node, c);
    c.push(Call(number));
    for local in [fg, bg, cursor] {
        let (kind, name, unset) = if local == cursor {
            (AwtCursor, "getType", "-1")
        } else {
            (Color, "getRGB", "")
        };
        c.extend([
            literal("\t", l),
            LocalGet(local),
            RefIsNull,
            If(REF),
            literal(unset, l),
            Else,
            LocalGet(local),
            Call(virtual_call(Builtin::Desktop(kind), name, "()I", l)?),
            Call(number),
            End,
        ]);
    }
    c.extend([
        literal("\t", l),
        LocalGet(font),
        RefIsNull,
        If(REF),
        literal("0\t0\t", l),
        Else,
    ]);
    spec(font, cursor, number, l, c)?;
    appearance_matrix(font, cursor, l, c)?;
    // The component colors have already been serialized. Keep the original
    // foreground for SWAP_COLORS and reuse the other locals for caption ink.
    let (map, scratch) = (tmp + 4, tmp + 5);
    field(l.classes.load_builtin(FACE), 6, font, c);
    c.extend([LocalTee(map), RefIsNull, I32Eqz, If(REF)]);
    super::super::layout::paints(map, scratch, cursor, bg, Some(fg), l, c)?;
    c.extend([
        LocalGet(cursor),
        RefIsNull,
        LocalGet(bg),
        RefIsNull,
        I32And,
        If(REF),
        literal("", l),
        Else,
        literal("\tpaint", l),
    ]);
    let caption = CaptionPaint {
        node,
        image: scratch,
        width: tmp + 6,
        number,
        to_chars,
        exchange,
    };
    for (role, local) in [(0, cursor), (1, bg)] {
        caption.send(local, role, l, c)?;
        c.push(literal("\t", l));
        caption_paint(local, number, l, c)?;
    }
    c.extend([
        Call(l.concatenate_strings(5)),
        End,
        Else,
        literal("", l),
        End,
        Call(l.concatenate_strings(2)),
    ]);
    c.extend([End, Call(l.concatenate_strings(10))]);
    display::send(to_chars, exchange, c);
    c.push(End);
    Ok(())
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Get(slot) => {
                resolve(class, 0, 1, slot, l, c);
                return Ok(vec![PAYLOAD]);
            }
            Self::IsSet(slot) => {
                field(class, slot, 0, c);
                c.extend([RefIsNull, I32Eqz]);
            }
            Self::Line(slot) => {
                field(class, 3, 0, c);
                c.extend([
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    literal("Mg", l),
                    Call(virtual_call(FM, "stringWidth", "(Ljava/lang/String;)I", l)?),
                    Drop,
                    End,
                ]);
                field(class, slot, 0, c);
            }
            Self::Advance | Self::Widths => {
                if l.browser.is_none() {
                    crate::wasm::bytecode::documents::throw(
                        Builtin::UnsupportedOperationException,
                        l,
                        c,
                    );
                    return Ok(vec![]);
                }
                let widths = matches!(self, Self::Widths);
                let (font, buf, index, output) = (2, 3, 4, 5);
                let chars = l.classes.load("[C")?;
                let ints = l.classes.load("[I")?;
                let number = static_call(
                    class,
                    Builtin::String,
                    "valueOf",
                    "(I)Ljava/lang/String;",
                    l,
                )?;
                if widths {
                    field(class, 5, 0, c);
                    c.extend([RefIsNull, If(E)]);
                } else {
                    nonnull(1, l, c);
                    c.extend([
                        LocalGet(1),
                        Call(virtual_call(Builtin::String, "length", "()I", l)?),
                        I32Eqz,
                        If(E),
                        I32Const(0),
                        Return,
                        End,
                    ]);
                    field(class, 3, 0, c);
                    c.extend([RefIsNull, I32Eqz, If(E), LocalGet(1)]);
                    field(class, 3, 0, c);
                    c.extend([Call(l.string_equals()), If(E)]);
                    field(class, 4, 0, c);
                    c.extend([Return, End, End]);
                }
                field(class, 0, 0, c);
                c.push(LocalSet(font));
                let mut locals = if widths {
                    vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]
                } else {
                    vec![PAYLOAD; 2]
                };
                let projection = Projection::new(&mut locals, !widths);
                projection.request(font, buf, widths, l, c)?;
                spec(font, buf, number, l, c)?;
                if widths {
                    c.push(Call(l.concatenate_strings(2)));
                } else {
                    c.extend([
                        literal("\t", l),
                        LocalGet(1),
                        Call(l.concatenate_strings(4)),
                    ]);
                }
                c.extend([
                    Call(virtual_call(Builtin::String, "toCharArray", "()[C", l)?),
                    RefCastNonNull(ARRAY_HEAP),
                    RefNull(ARRAY_HEAP),
                    I32Const(if widths { 512 } else { 6 }),
                    l.new_array(chars),
                    LocalTee(buf),
                    RefCastNonNull(ARRAY_HEAP),
                    Call(l.import(Import::BrowserExchange)),
                    Drop,
                ]);
                if widths {
                    c.extend([
                        I32Const(256),
                        ArrayNewDefault(ints),
                        LocalSet(output),
                        Loop(E),
                        LocalGet(output),
                        cast(ints),
                        LocalGet(index),
                        I32Const(1),
                        I32ShrU,
                    ]);
                    measurement::integer(chars, buf, Some(index), 0, c);
                    projection.pixels(4, c);
                    c.extend([
                        ArraySet(ints),
                        LocalGet(index),
                        I32Const(2),
                        I32Add,
                        LocalTee(index),
                        I32Const(512),
                        I32LtU,
                        BrIf(0),
                        End,
                    ]);
                    put(class, 0, 5, LocalGet(output), c);
                    c.extend([
                        End,
                        I32Const(256),
                        ArrayNewDefault(ints),
                        LocalTee(output),
                        cast(ints),
                        I32Const(0),
                    ]);
                    field(class, 5, 0, c);
                    c.extend([
                        cast(ints),
                        I32Const(0),
                        I32Const(256),
                        ArrayCopy {
                            array_type_index_dst: ints,
                            array_type_index_src: ints,
                        },
                        LocalGet(output),
                    ]);
                    return Ok(locals);
                }
                for (slot, offset) in [(4, 0), (1, 2), (2, 4)] {
                    c.extend([LocalGet(0), cast(class)]);
                    measurement::integer(chars, buf, None, offset, c);
                    projection.pixels(slot, c);
                    c.push(store(class, slot));
                }
                put(class, 0, 3, LocalGet(1), c);
                field(class, 4, 0, c);
                return Ok(locals);
            }
        }
        Ok(vec![])
    }
}
