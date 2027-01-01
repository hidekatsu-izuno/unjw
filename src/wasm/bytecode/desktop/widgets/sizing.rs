//! Resolve virtual child measurements in the guest, including application
//! overrides, then let the Rust runtime combine the resulting dimensions.
use super::*;
use crate::wasm::archive_runtime::{Import, awt_layout::*};
use W::*;
const E: BlockType = BlockType::Empty;
const CONTAINER: Builtin = Builtin::Desktop(Container);

fn grid_division_error<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(If(E));
    exceptions::throw_new_with_message(
        l.exception(Builtin::ArithmeticException),
        Call(crate::wasm::bytecode::concat::word("/ by zero", l)),
        c,
    );
    c.push(End);
}

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    preferred: bool,
    arrange: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let kind = [
        (FlowLayout, FLOW),
        (GridLayout, GRID),
        (CardLayout, CARD),
        (GridBagLayout, BAG),
    ]
    .into_iter()
    .find(|(ty, _)| l.classes.load_builtin(Builtin::Desktop(*ty)) == class)
    .unwrap()
    .1;
    let dim = l.builtin_instance(point::DIMENSION);
    let children = l.classes.load("[Ljava/awt/Component;")?;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let ints = l.classes.load("[I")?;
    let (list, sizes, tags, constraints, child, size, tmp) = (2, 3, 4, 5, 6, 7, 8);
    let (index, count, width, height) = (9, 10, 11, 12);
    let (output, report) = (13, 14);
    let stride = if kind == BAG { GRID_BAG_RECORD } else { 5 };
    let minimum = height;
    let any_visible = width;
    let chars = l.classes.load("[C")?;
    c.extend([
        LocalGet(1),
        Call(virtual_call(
            CONTAINER,
            "getComponents",
            "()[Ljava/awt/Component;",
            l,
        )?),
        LocalTee(list),
        cast(children),
        ArrayLen,
        LocalSet(count),
    ]);
    if arrange {
        c.extend([
            LocalGet(count),
            I32Const(stride),
            I32Mul,
            ArrayNewDefault(ints),
            LocalSet(output),
            I32Const(if kind == BAG { REPORT_WORDS } else { 0 }),
            ArrayNewDefault(chars),
            LocalSet(report),
        ]);
        if kind == BAG {
            c.extend([Loop(E), I32Const(0), LocalSet(index)]);
        }
    }
    c.extend([
        LocalGet(count),
        ArrayNewDefault(objects),
        LocalSet(sizes),
        LocalGet(count),
    ]);
    if kind == BAG {
        c.extend([I32Const(3), I32Mul]);
    }
    c.extend([
        ArrayNewDefault(ints),
        LocalSet(tags),
        if kind == BAG {
            LocalGet(count)
        } else {
            I32Const(0)
        },
        ArrayNewDefault(objects),
        LocalSet(constraints),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(count),
        I32GeU,
        BrIf(1),
        LocalGet(list),
        cast(children),
        LocalGet(index),
        ArrayGet(children),
        LocalSet(child),
        Block(E),
    ]);
    if arrange && kind == CARD {
        c.extend([
            LocalGet(any_visible),
            LocalGet(child),
            Call(virtual_call(COMPONENT, "isVisible", "()Z", l)?),
            I32Or,
            LocalSet(any_visible),
        ]);
    }
    if !matches!(kind, GRID | CARD) {
        c.extend([
            LocalGet(child),
            Call(virtual_call(COMPONENT, "isVisible", "()Z", l)?),
            I32Eqz,
            BrIf(0),
        ]);
    }
    if !arrange || !matches!(kind, GRID | CARD) {
        c.extend([LocalGet(sizes), cast(objects), LocalGet(index)]);
        let mut query = |name| -> Result<_> {
            Ok(Call(virtual_call(
                COMPONENT,
                name,
                "()Ljava/awt/Dimension;",
                l,
            )?))
        };
        if arrange && kind == BAG {
            c.extend([
                LocalGet(minimum),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(child),
                query("getMinimumSize")?,
                Else,
                LocalGet(child),
                query("getPreferredSize")?,
                End,
            ]);
        } else {
            c.extend([
                LocalGet(child),
                query(if preferred {
                    "getPreferredSize"
                } else {
                    "getMinimumSize"
                })?,
            ]);
        }
        c.extend([LocalTee(size), ArraySet(objects)]);
    }
    if kind == FLOW {
        field(class, 3, 0, c);
        c.extend([
            If(E),
            LocalGet(tags),
            cast(ints),
            LocalGet(index),
            LocalGet(child),
        ]);
        field(dim, 0, size, c);
        field(dim, 1, size, c);
        c.extend([
            Call(virtual_call(COMPONENT, "getBaseline", "(II)I", l)?),
            ArraySet(ints),
            End,
        ]);
    }
    if kind == BAG {
        c.extend([
            LocalGet(constraints),
            cast(objects),
            LocalGet(index),
            LocalGet(0),
            LocalGet(child),
            Call(virtual_call_from(
                class,
                bag::MANAGER,
                "lookupConstraints",
                "(Ljava/awt/Component;)Ljava/awt/GridBagConstraints;",
                l,
            )?),
            LocalTee(tmp),
            ArraySet(objects),
        ]);
        let cell = l.classes.load_builtin(bag::CELL);
        // Three fields per child: baseline, resize behavior, and the
        // adjacent-height sample needed by CENTER_OFFSET.
        let tag = |slot, c: &mut Vec<W<'static>>| {
            c.extend([
                LocalGet(tags),
                cast(ints),
                LocalGet(index),
                I32Const(3),
                I32Mul,
                I32Const(slot),
                I32Add,
            ])
        };
        let baseline = virtual_call(COMPONENT, "getBaseline", "(II)I", l)?;
        let sample = |extra, c: &mut Vec<W<'static>>| {
            c.push(LocalGet(child));
            for axis in 0..2 {
                field(dim, axis, size, c);
                field(cell, 9 + axis, tmp, c);
                c.push(I32Add);
            }
            c.extend([I32Const(extra), I32Add, Call(baseline)]);
        };
        field(cell, 6, tmp, c);
        c.extend([I32Const(256), I32Sub, I32Const(512), I32LeU, If(E)]);
        tag(0, c);
        sample(0, c);
        c.extend([
            LocalTee(width),
            ArraySet(ints),
            LocalGet(width),
            I32Const(0),
            I32GeS,
            If(E),
        ]);
        tag(1, c);
        c.extend([
            LocalGet(child),
            Call(virtual_call(
                COMPONENT,
                "getBaselineResizeBehavior",
                "()Ljava/awt/Component$BaselineResizeBehavior;",
                l,
            )?),
            Call(virtual_call(Builtin::Enum, "ordinal", "()I", l)?),
            LocalTee(width),
            ArraySet(ints),
            LocalGet(width),
            I32Const(2),
            I32Eq,
            If(E),
        ]);
        tag(2, c);
        sample(1, c);
        c.extend([ArraySet(ints), End, End, End]);
    }
    c.extend([
        End,
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalSet(index),
        Br(0),
        End,
        End,
        LocalGet(1),
        Call(virtual_call(
            CONTAINER,
            "getInsets",
            "()Ljava/awt/Insets;",
            l,
        )?),
        LocalSet(tmp),
    ]);
    let mut locals = vec![PAYLOAD; 7];
    locals.extend([ValType::I32; 4]);
    if arrange {
        locals.extend([PAYLOAD; 2]);
        if kind == BAG {
            c.extend([
                I32Const(BAG_MINIMUM),
                I32Const(BAG),
                LocalGet(minimum),
                Select,
            ]);
        } else {
            c.push(I32Const(kind));
        }
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(sizes),
            cast(objects),
            LocalGet(tags),
            cast(ints),
            LocalGet(output),
            cast(ints),
            LocalGet(tmp),
            cast(l.classes.load_builtin(point::INSETS)),
        ]);
        for name in ["getWidth", "getHeight"] {
            c.extend([LocalGet(1), Call(virtual_call(COMPONENT, name, "()I", l)?)]);
        }
        c.extend([
            LocalGet(1),
            Call(virtual_call(
                COMPONENT,
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;",
                l,
            )?),
            Call(virtual_call(
                Builtin::Desktop(ComponentOrientation),
                "isLeftToRight",
                "()Z",
                l,
            )?),
            LocalGet(constraints),
            cast(objects),
            LocalGet(report),
            cast(chars),
            Call(l.import(Import::AwtLayoutBounds)),
        ]);
        if kind == BAG {
            // Retry with minimum sizes only when the preferred grid does not fit.
            c.extend([LocalTee(minimum), BrIf(0), End]);
            put(class, 0, measurement::REPORT, LocalGet(report), c);
        } else if kind == GRID {
            grid_division_error(l, c);
        } else {
            c.push(Drop);
        }
        c.extend([
            I32Const(0),
            LocalSet(index),
            Block(E),
            Loop(E),
            LocalGet(index),
            LocalGet(count),
            I32GeU,
            BrIf(1),
        ]);
        // Each record contains a placement flag and four coordinates. Leave
        // invisible flow children and superseded border regions untouched.
        let read = |offset, c: &mut Vec<W<'static>>| {
            c.extend([
                LocalGet(output),
                cast(ints),
                LocalGet(index),
                I32Const(stride),
                I32Mul,
                I32Const(offset),
                I32Add,
                ArrayGet(ints),
            ])
        };
        read(0, c);
        c.extend([
            If(E),
            LocalGet(list),
            cast(children),
            LocalGet(index),
            ArrayGet(children),
        ]);
        if kind == BAG {
            let (base, trial, w, h) = (15, 16, 17, 18);
            locals.extend([ValType::I32; 4]);
            c.push(LocalTee(child));
            read(0, c);
            c.extend([I32Const(CHECK_BASELINE), I32GeS, If(E)]);
            read(3, c);
            c.push(LocalSet(w));
            read(4, c);
            c.push(LocalSet(h));
            let baseline = virtual_call(COMPONENT, "getBaseline", "(II)I", l)?;
            // Accept the proposed height if both halves fit. For a stretching
            // child, try a shorter height once before reverting to its size
            // from the preferred/minimum pass.
            c.extend([
                Block(E),
                Block(E),
                LocalGet(child),
                LocalGet(w),
                LocalGet(h),
                Call(baseline),
                LocalTee(base),
                I32Const(0),
                I32LtS,
                BrIf(0),
                LocalGet(base),
            ]);
            read(6, c);
            c.extend([I32GtS, BrIf(0), LocalGet(h), LocalGet(base), I32Sub]);
            read(8, c);
            c.extend([I32Const(2), I32Mul, I32Sub]);
            read(7, c);
            c.extend([I32LeS, BrIf(1)]);
            read(0, c);
            c.extend([
                I32Const(STRETCH_BASELINE),
                I32Ne,
                BrIf(0),
                LocalGet(child),
                LocalGet(w),
            ]);
            read(7, c);
            read(8, c);
            c.extend([
                I32Add,
                LocalGet(base),
                I32Add,
                LocalTee(h),
                Call(baseline),
                LocalTee(trial),
                I32Const(0),
                I32LtS,
                BrIf(0),
                LocalGet(trial),
                LocalGet(base),
                I32GtS,
                BrIf(0),
                LocalGet(trial),
                LocalSet(base),
                Br(1),
                End,
                LocalGet(sizes),
                cast(objects),
                LocalGet(index),
                ArrayGet(objects),
                LocalSet(size),
            ]);
            field(dim, 0, size, c);
            c.push(LocalSet(w));
            field(dim, 1, size, c);
            c.push(LocalSet(h));
            read(5, c);
            c.extend([LocalSet(base), End]);
            // Store the resolved rectangle back into the record for setBounds.
            for slot in 2..=4 {
                c.extend([
                    LocalGet(output),
                    cast(ints),
                    LocalGet(index),
                    I32Const(stride),
                    I32Mul,
                    I32Const(slot),
                    I32Add,
                ]);
                match slot {
                    2 => {
                        read(2, c);
                        c.extend([LocalGet(base), I32Sub]);
                    }
                    3 => c.push(LocalGet(w)),
                    _ => c.push(LocalGet(h)),
                }
                c.push(ArraySet(ints));
            }
            c.push(End);
        }
        for offset in 1..=4 {
            read(offset, c);
        }
        c.extend([
            Call(virtual_call(COMPONENT, "setBounds", "(IIII)V", l)?),
            End,
            LocalGet(index),
            I32Const(1),
            I32Add,
            LocalSet(index),
            Br(0),
            End,
            End,
        ]);
        if kind == CARD {
            c.extend([
                LocalGet(count),
                I32Eqz,
                I32Eqz,
                LocalGet(any_visible),
                I32Eqz,
                I32And,
                If(E),
                LocalGet(list),
                cast(children),
                I32Const(0),
                ArrayGet(children),
                I32Const(1),
                Call(virtual_call(COMPONENT, "setVisible", "(Z)V", l)?),
                End,
            ]);
        }
        return Ok(locals);
    }
    if kind == GRID {
        // Measurement divides by columns whenever rows is nonpositive.
        field(class, layout::ROWS, 0, c);
        c.extend([I32Const(0), I32LeS]);
        field(class, layout::COLS, 0, c);
        c.extend([I32Eqz, I32And]);
        grid_division_error(l, c);
    }
    c.extend([
        I32Const(if kind == FLOW && !preferred {
            FLOW_MINIMUM
        } else {
            kind
        }),
        LocalGet(0),
        cast(class),
        LocalGet(sizes),
        cast(objects),
        LocalGet(tags),
        cast(ints),
        LocalGet(constraints),
        cast(objects),
        Call(l.import(Import::AwtLayoutSize)),
        LocalSet(height),
        LocalSet(width),
    ]);
    let insets = l.classes.load_builtin(point::INSETS);
    for (axis, first) in [(width, 1), (height, 0)] {
        c.push(LocalGet(axis));
        field(insets, first, tmp, c);
        field(insets, first + 2, tmp, c);
        c.extend([I32Add, I32Add]);
    }
    c.push(StructNew(dim));
    Ok(locals)
}
