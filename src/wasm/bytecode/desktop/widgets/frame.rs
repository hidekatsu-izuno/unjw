//! Keep normal bounds independent of a maximized browser surface.
use super::*;
use W::*;
const E: BlockType = BlockType::Empty;
const WINDOW: Builtin = Builtin::Desktop(Window);
const FRAME: Builtin = Builtin::Desktop(Frame);
pub(super) const STATE: u32 = BASE + 5;
pub(super) const LISTENERS: u32 = STATE + 1;
pub(super) const RELATIVE: u32 = STATE + 2;
const ANCHOR: u32 = STATE + 3;
pub(super) const MAXIMIZED_BOUNDS: u32 = window::LAST_CHILD + 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Icon,
    Change(bool),
    Relative,
    Event(bool, bool),
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Icon => {
                field(class, STATE, 0, c);
                c.extend([I32Const(1), I32And]);
            }
            Self::Relative => {
                put(class, 0, window::PLATFORM, I32Const(0), c);
                put(class, 0, RELATIVE, I32Const(1), c);
                put(class, 0, ANCHOR, LocalGet(1), c);
                put(class, 0, MEASURED, NIL, c);
            }
            Self::Event(opposite, states) => {
                c.extend([LocalGet(1), RefIsNull, If(E)]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                c.push(End);
                put(class, 0, 0, LocalGet(1), c);
                put(class, 0, 1, LocalGet(2), c);
                if opposite {
                    put(class, 0, 4, LocalGet(3), c);
                }
                if states {
                    put(class, 0, 2, LocalGet(3 + u32::from(opposite)), c);
                    put(class, 0, 3, LocalGet(4 + u32::from(opposite)), c);
                }
            }
            Self::Change(icon_only) => {
                field(class, STATE, 0, c);
                c.push(LocalSet(2));
                if icon_only {
                    c.extend([
                        LocalGet(2),
                        I32Const(!1),
                        I32And,
                        LocalGet(1),
                        I32Const(1),
                        I32Eq,
                        I32Or,
                        LocalSet(1),
                    ]);
                }
                c.extend([
                    LocalGet(1),
                    I32Const(7),
                    I32GtU,
                    LocalGet(1),
                    LocalGet(2),
                    I32Eq,
                    I32Or,
                    If(E),
                    Return,
                    End,
                ]);
                put(class, 0, STATE, LocalGet(1), c);
                put(class, 0, MEASURED, NIL, c);
                field(class, HIDDEN, 0, c);
                c.extend([
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    I32Xor,
                    I32Const(1),
                    I32And,
                    If(E),
                    LocalGet(1),
                    I32Const(1),
                    I32And,
                    If(E),
                ]);
                window::iconify(3, 4, l, c)?;
                window::dispatch(0, 203, l, c)?;
                c.push(Else);
                // Restore the last focus owner after the content is visible again.
                // An explicit request in a deiconification listener takes priority.
                if let Some(d) = l.browser {
                    window::schedule_focus(l.classes.load_builtin(WINDOW), d, c);
                }
                window::dispatch(0, 204, l, c)?;
                c.extend([End, End]);
                c.extend([
                    LocalGet(0), LocalGet(0), I32Const(209), LocalGet(2), LocalGet(1), NIL,
                    StructNew(l.builtin_instance(Builtin::Desktop(WindowEvent))),
                    Call(routing::send(l)?),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD, ValType::I32]);
            }
        }
        Ok(vec![])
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
) {
    let window = l.classes.load_builtin(WINDOW);
    let frame = l.classes.load_builtin(FRAME);
    let component = l.classes.load_builtin(COMPONENT);
    let dim = l.classes.load_builtin(point::DIMENSION);
    c.extend([
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(window)),
        If(E),
    ]);
    icons::render(node, tmp, number, to_chars, exchange, l, c);
    for state in [false, true] {
        if state {
            c.extend([
                LocalGet(node),
                RefTestNonNull(HeapType::Concrete(frame)),
                If(E),
            ]);
        }
        c.push(literal(if state { "frameState\t" } else { "desktop\t" }, l));
        field(window, ID, node, c);
        c.extend([Call(number), literal("\t", l)]);
        if state {
            field(window, STATE, node, c);
        } else {
            field(window, window::RANK, node, c);
        }
        c.extend([Call(number), literal("\tfalse", l), literal("\ttrue", l)]);
        field(window, window::FIXED, node, c);
        c.push(TypedSelect(PAYLOAD));
        if state {
            // Keep the default frameState message unchanged. Only a custom
            // rectangle adds the four optional fields, in x/y/width/height order.
            field(frame, MAXIMIZED_BOUNDS, node, c);
            c.extend([LocalTee(tmp), RefIsNull, If(BlockType::Result(PAYLOAD)), literal("", l), Else]);
            let rect = l.classes.load_builtin(rectangle::OWNER);
            for axis in 0..4 {
                c.push(literal("\t", l));
                field(rect, axis, tmp, c);
                c.push(Call(number));
            }
            c.extend([Call(l.concatenate_strings(8)), End]);
        } else {
            field(window, MINIMUM, node, c);
            c.push(LocalSet(tmp));
            for i in 0..2 {
                c.extend([
                    literal("\t", l),
                    LocalGet(tmp),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                ]);
                field(dim, i, tmp, c);
                c.extend([End, Call(number)]);
            }
            c.push(literal("\t", l));
            field(window, RELATIVE, node, c);
            c.push(If(BlockType::Result(ValType::I32)));
            field(window, ANCHOR, node, c);
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
            ]);
            field(component, ID, tmp, c);
            c.extend([End, Else, I32Const(-1), End, Call(number), literal("\t", l)]);
            field(window, window::BARE, node, c);
            c.extend([Call(number), literal("\t", l)]);
            field(window, window::OPACITY, node, c);
            c.extend([
                F32Const(1_000_000f32.into()),
                F32Mul,
                F32Nearest,
                I32TruncSatF32S,
                Call(number),
            ]);
            for slot in [window::FOCUSABLE, window::AUTO_REQUEST] {
                c.push(literal("\t", l));
                field(window, slot, node, c);
                c.push(Call(number));
            }
            // Send a trailing flag only when dynamic layout is enabled.
            c.extend([literal("\t1", l), literal("", l)]);
            toolkit::dynamic_layout(l, c);
            c.push(TypedSelect(PAYLOAD));
        }
        c.push(Call(l.concatenate_strings(if state { 6 } else { 20 })));
        display::send(to_chars, exchange, c);
        if state {
            c.push(End);
        }
    }
    c.push(End);
}

pub(super) fn input<R: Read + Seek>(
    node: u32,
    op: u32,
    buffer: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let window = l.classes.load_builtin(WINDOW);
    let frame = l.classes.load_builtin(FRAME);
    let chars = l.classes.load("[C")?;
    let dim = l.classes.load_builtin(point::DIMENSION);
    c.extend([
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(frame)),
        If(E),
    ]);
    field(window, window::BARE, node, c);
    c.extend([I32Eqz, If(E)]);
    for action in [26, 27, 28] {
        c.extend([LocalGet(op), I32Const(action), I32Eq, If(E), LocalGet(node)]);
        match action {
            26 => {
                field(window, STATE, node, c);
                c.extend([I32Const(1), I32Or]);
            }
            27 => {
                field(window, window::FIXED, node, c);
                c.push(If(BlockType::Result(ValType::I32)));
                field(window, STATE, node, c);
                c.extend([Else, I32Const(6), End]);
            }
            _ => {
                field(window, STATE, node, c);
                c.extend([I32Const(1), I32And, If(BlockType::Result(ValType::I32))]);
                field(window, STATE, node, c);
                c.extend([I32Const(!1), I32And, Else, I32Const(0), End]);
            }
        }
        c.extend([
            Call(virtual_call(FRAME, "setExtendedState", "(I)V", l)?),
            End,
        ]);
    }
    c.extend([
        End,
        End,
        LocalGet(node),
        RefTestNonNull(HeapType::Concrete(window)),
        LocalGet(op),
        I32Const(29),
        I32Eq,
        I32And,
        If(E),
    ]);
    field(window, STATE, node, c);
    field(window, window::BARE, node, c);
    c.extend([I32Or, I32Eqz, If(E)]);
    field(window, MINIMUM, node, c);
    c.extend([LocalSet(tmp), LocalGet(node)]);
    for i in 0..4 {
        if i < 2 {
            measurement::integer(chars, buffer, None, 2 + i * 2, c);
            continue;
        }
        field(window, window::FIXED, node, c);
        c.push(If(BlockType::Result(ValType::I32)));
        geometry::value(node, X + i as u32, l, c);
        c.push(Else);
        measurement::integer(chars, buffer, None, 2 + i * 2, c);
        c.push(F64ConvertI32S);
        c.extend([
            LocalGet(tmp),
            RefIsNull,
            If(BlockType::Result(ValType::I32)),
            I32Const(0),
            Else,
        ]);
        field(dim, i as u32 - 2, tmp, c);
        c.extend([End, F64ConvertI32S, F64Max, I32TruncSatF64S, End]);
    }
    c.extend([
        Call(virtual_call(COMPONENT, "setBounds", "(IIII)V", l)?),
        End,
        End,
    ]);
    Ok(())
}
