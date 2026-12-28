//! Coordinates are local to the parent. Keep layout measurements separate
//! from sizes requested by the application to avoid feedback on resize.
use super::*;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Operation {
    Axis(u32),
    Screen,
    Copy(u32, bool),
    Contains(bool),
    Hit(bool, bool),
    Size(u32),
    Alignment(Option<bool>),
    LayoutMaximum,
    Apply,
    Orientation,
}

pub(super) fn value<R: Read + Seek>(
    node: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let class = l.classes.load_builtin(COMPONENT);
    field(class, MEASURED, node, c);
    c.extend([W::RefIsNull, W::If(BlockType::Result(ValType::I32))]);
    field(class, slot, node, c);
    c.push(W::Else);
    field(class, MEASURED, node, c);
    let rect = l.classes.load_builtin(rectangle::OWNER);
    c.extend([
        cast(rect),
        W::StructGet {
            struct_type_index: rect,
            field_index: slot - X,
        },
        W::End,
    ]);
}

pub(super) fn requested<R: Read + Seek>(
    class: u32,
    node: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    // Application layout managers assign the actual bounds, even when
    // a child has a different explicit preferred size.
    field(class, PARENT, node, c);
    c.extend([
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    field(class, PARENT, node, c);
    c.extend([
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index: LAYOUT_VALID,
        },
        W::End,
    ]);
    field(class, PREFERRED, node, c);
    c.extend([
        W::RefIsNull,
        W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(class, slot, node, c);
    c.push(W::Else);
    field(class, PREFERRED, node, c);
    let dim = l.classes.load_builtin(point::DIMENSION);
    c.extend([
        cast(dim),
        W::StructGet {
            struct_type_index: dim,
            field_index: slot - WIDTH,
        },
        W::End,
    ]);
}

fn contains<R: Read + Seek>(node: u32, x: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    for axis in 0..2 {
        c.extend([
            W::LocalGet(x + axis),
            W::I32Const(0),
            W::I32GeS,
            W::LocalGet(x + axis),
        ]);
        value(node, WIDTH + axis, l, c);
        c.extend([W::I32LtS, W::I32And]);
    }
    c.push(W::I32And);
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let class = l.classes.load_builtin(COMPONENT);
        match self {
            Self::Axis(index) => value(0, index, l, c),
            Self::Screen => {
                use W::*;
                let empty = BlockType::Empty;
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(COMPONENT, "isShowing", "()Z", l)?),
                    I32Eqz,
                    If(empty),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Desktop(IllegalComponentStateException)),
                    literal("component must be showing on the screen to determine its location", l),
                    c,
                );
                c.push(End);
                if let Some(display) = l.browser {
                    // A query immediately after show() can precede the first
                    // snapshot. Never re-enter the display loop from paint().
                    field(class, MEASURED, 0, c);
                    c.extend([
                        RefIsNull,
                        GlobalGet(display.rendering),
                        I32Eqz,
                        I32And,
                        If(empty),
                    ]);
                    Method::Synchronize.emit(class, l, c)?;
                    c.push(End);
                }
                // Add live bounds so moving an ancestor takes effect immediately,
                // even before the next measurement from the browser.
                c.extend([LocalGet(0), LocalSet(1), Loop(empty)]);
                for axis in 0..2 {
                    c.push(LocalGet(2 + axis));
                    value(1, X + axis, l, c);
                    field(class, SCREEN_OFFSET + axis, 1, c);
                    c.extend([I32Add, I32Add, LocalSet(2 + axis)]);
                }
                field(class, PARENT, 1, c);
                c.extend([
                    LocalTee(1), RefIsNull, I32Eqz, BrIf(0), End,
                    LocalGet(2), LocalGet(3),
                    StructNew(l.builtin_instance(point::OWNER)),
                ]);
                return Ok(vec![PAYLOAD, ValType::I32, ValType::I32]);
            }
            Self::Copy(start, reuse) => {
                let (kind, first, count) = match start {
                    X => (point::OWNER, X, 2),
                    WIDTH => (point::DIMENSION, WIDTH, 2),
                    _ => (rectangle::OWNER, X, 4),
                };
                let ty = l.builtin_instance(kind);
                if reuse {
                    c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
                }
                c.extend([W::StructNewDefault(ty), W::LocalSet(1)]);
                if reuse {
                    c.push(W::End);
                }
                for i in 0..count {
                    c.extend([W::LocalGet(1), cast(ty)]);
                    value(0, first + i, l, c);
                    c.push(store(ty, i));
                }
                c.push(W::LocalGet(1));
                if !reuse {
                    return Ok(vec![PAYLOAD]);
                }
            }
            Self::LayoutMaximum => {
                c.extend([
                    W::I32Const(i32::MAX),
                    W::I32Const(i32::MAX),
                    W::StructNew(l.builtin_instance(point::DIMENSION)),
                ]);
            }
            Self::Alignment(axis) => {
                if let Some(horizontal) = axis {
                    let manager = Builtin::Desktop(LayoutManager2);
                    let ty = l.classes.load_builtin(manager);
                    field(class, LAYOUT, 0, c);
                    l.type_test(ty, c);
                    c.push(W::If(BlockType::Empty));
                    field(class, LAYOUT, 0, c);
                    c.extend([
                        W::LocalGet(0),
                        W::Call(virtual_call(
                            manager,
                            if horizontal {
                                "getLayoutAlignmentX"
                            } else {
                                "getLayoutAlignmentY"
                            },
                            "(Ljava/awt/Container;)F",
                            l,
                        )?),
                        W::Return,
                        W::End,
                    ]);
                }
                c.push(W::F32Const(0.5f32.into()));
            }
            Self::Size(slot) => {
                let dim = l.builtin_instance(point::DIMENSION);
                field(class, slot, 0, c);
                c.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
                if slot != MAXIMUM {
                    field(class, LAYOUT, 0, c);
                    c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                    field(class, LAYOUT, 0, c);
                    c.extend([
                        W::LocalGet(0),
                        W::Call(virtual_call(
                            Builtin::Desktop(LayoutManager),
                            if slot == PREFERRED {
                                "preferredLayoutSize"
                            } else {
                                "minimumLayoutSize"
                            },
                            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                            l,
                        )?),
                        W::LocalTee(1),
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                        NIL,
                        W::Return,
                        W::End,
                        W::Else,
                    ]);
                }
                match slot {
                    MAXIMUM => {
                        let manager = Builtin::Desktop(LayoutManager2);
                        let ty = l.classes.load_builtin(manager);
                        field(class, LAYOUT, 0, c);
                        l.type_test(ty, c);
                        c.push(W::If(BlockType::Empty));
                        field(class, LAYOUT, 0, c);
                        c.extend([
                            W::LocalGet(0),
                            W::Call(virtual_call(
                                manager,
                                "maximumLayoutSize",
                                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                                l,
                            )?),
                            W::LocalTee(1),
                            W::RefIsNull,
                            W::If(BlockType::Empty),
                            NIL,
                            W::Return,
                            W::End,
                            W::Else,
                            W::I32Const(i16::MAX.into()),
                            W::I32Const(i16::MAX.into()),
                            W::StructNew(dim),
                            W::Return,
                            W::End,
                        ]);
                    }
                    PREFERRED => {
                        c.extend([
                            W::LocalGet(0),
                            W::Call(virtual_call(
                                COMPONENT,
                                "getMinimumSize",
                                "()Ljava/awt/Dimension;",
                                l,
                            )?),
                            W::Return,
                        ]);
                    }
                    _ => {
                        for i in 0..2 {
                            value(0, WIDTH + i, l, c);
                        }
                        c.extend([W::StructNew(dim), W::Return]);
                    }
                }
                if slot != MAXIMUM {
                    c.push(W::End);
                }
                c.push(W::End);
                for i in 0..2 {
                    field(dim, i, 1, c);
                }
                c.push(W::StructNew(dim));
                return Ok(vec![PAYLOAD]);
            }
            Self::Contains(p) | Self::Hit(_, p) => {
                let mut locals = vec![];
                let x = if p {
                    null_check(l, c);
                    let pt = l.classes.load_builtin(point::OWNER);
                    for i in 0..2 {
                        field(pt, i, 1, c);
                        c.push(W::LocalSet(2 + i));
                    }
                    locals.extend([ValType::I32; 2]);
                    2
                } else {
                    1
                };
                if matches!(self, Self::Contains(false)) {
                    contains(0, x, l, c);
                    return Ok(locals);
                }
                c.extend([W::LocalGet(0), W::LocalGet(x), W::LocalGet(x + 1)]);
                if let Self::Hit(deep, true) = self {
                    let (owner, method) = if deep {
                        (Builtin::Desktop(Container), "findComponentAt")
                    } else {
                        (COMPONENT, "getComponentAt")
                    };
                    c.push(W::Call(virtual_call(owner, method, "(II)Ljava/awt/Component;", l)?));
                    return Ok(locals);
                }
                let test = virtual_call(COMPONENT, "contains", "(II)Z", l)?;
                c.push(W::Call(test));
                let Self::Hit(deep, _) = self else {
                    return Ok(locals);
                };
                c.push(W::I32Eqz);
                if deep {
                    c.extend([W::LocalGet(0), W::Call(virtual_call(COMPONENT, "isVisible", "()Z", l)?),
                        W::I32Eqz, W::I32Or]);
                }
                c.extend([W::If(BlockType::Empty), NIL, W::Return, W::End]);
                let child = x + 2;
                let offset = child + 1;
                locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
                field(class, FIRST, 0, c);
                c.extend([
                    W::LocalSet(child),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(child),
                    W::RefIsNull,
                    W::BrIf(1),
                ]);
                c.extend([W::LocalGet(child), W::Call(virtual_call(COMPONENT, "isVisible", "()Z", l)?),
                    W::If(BlockType::Empty)]);
                for i in 0..2 {
                    c.push(W::LocalGet(x + i));
                    value(child, X + i, l, c);
                    c.extend([W::I32Sub, W::LocalSet(offset + i)]);
                }
                c.extend([W::LocalGet(child), W::LocalGet(offset), W::LocalGet(offset + 1),
                    W::Call(test)]);
                c.push(W::If(BlockType::Empty));
                if deep {
                    let container = Builtin::Desktop(Container);
                    c.extend([
                        W::LocalGet(child),
                        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(container))),
                        W::If(BlockType::Empty),
                        W::LocalGet(child),
                        W::LocalGet(offset),
                        W::LocalGet(offset + 1),
                        W::Call(virtual_call(
                            container,
                            "findComponentAt",
                            "(II)Ljava/awt/Component;",
                            l,
                        )?),
                        W::Return,
                        W::End,
                    ]);
                }
                c.extend([W::LocalGet(child), W::Return, W::End, W::End]);
                field(class, NEXT, child, c);
                c.extend([W::LocalSet(child), W::Br(0), W::End, W::End, W::LocalGet(0)]);
                return Ok(locals);
            }
            Self::Orientation => {
                let ty = Builtin::Desktop(ComponentOrientation);
                let owner = l.classes.load_builtin(ty);
                field(class, ORIENTATION, 0, c);
                c.extend([
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(l.initialize(owner)),
                    W::GlobalGet(l.object_constant(ty, "UNKNOWN").index),
                    W::Else,
                ]);
                field(class, ORIENTATION, 0, c);
                c.push(W::End);
            }
            Self::Apply => {
                null_check(l, c);
                put(class, 0, ORIENTATION, W::LocalGet(1), c);
                field(class, FIRST, 0, c);
                c.extend([
                    W::LocalSet(2),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(2),
                    W::RefIsNull,
                    W::BrIf(1),
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        COMPONENT,
                        "applyComponentOrientation",
                        "(Ljava/awt/ComponentOrientation;)V",
                        l,
                    )?),
                ]);
                field(class, NEXT, 2, c);
                c.extend([W::LocalSet(2), W::Br(0), W::End, W::End]);
                return Ok(vec![PAYLOAD]);
            }
        }
        Ok(vec![])
    }
}
