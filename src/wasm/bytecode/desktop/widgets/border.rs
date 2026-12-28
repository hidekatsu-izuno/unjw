//! BorderLayout keeps the four relative constraints separate from the five
//! physical ones. Orientation and precedence are resolved at layout time.
use super::*;
use crate::wasm::bytecode::documents::nonnull;
use W::*;

const OWNER: Builtin = Builtin::Desktop(BorderLayout);
const E: BlockType = BlockType::Empty;
const CENTER: u32 = 2;
const NORTH: u32 = 3;
const SOUTH: u32 = 4;
const WEST: u32 = 5;
const EAST: u32 = 6;
const FIRST_LINE: u32 = 7;
const LAST_LINE: u32 = 8;
const FIRST_ITEM: u32 = 9;
const LAST_ITEM: u32 = 10;
pub(super) fn serial_slot(name: &str) -> Option<u32> {
    Some(match name {
        "center" => CENTER,
        "north" => NORTH,
        "south" => SOUTH,
        "west" => WEST,
        "east" => EAST,
        "firstLine" => FIRST_LINE,
        "lastLine" => LAST_LINE,
        "firstItem" => FIRST_ITEM,
        "lastItem" => LAST_ITEM,
        _ => return None,
    })
}

const NAMES: [&str; 9] = [
    "Center", "North", "South", "West", "East", "First", "Last", "Before", "After",
];
const LOOKUP: &str = "(Ljava/awt/Container;Ljava/lang/Object;)Ljava/awt/Component;";
const LEGACY: &str = "(Ljava/lang/String;Ljava/awt/Component;)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Add(bool),
    Remove,
    Constraints,
    Lookup(bool),
    Measure(bool),
    Arrange,
}

fn orientation<R: Read + Seek>(
    target: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        LocalGet(target),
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
    ]);
    Ok(())
}

// A relative component masks the physical one even when it is hidden.
fn resolve(class: u32, slot: u32, ltr: u32, c: &mut Vec<W<'static>>) {
    let relative = |c: &mut Vec<W<'static>>| match slot {
        NORTH => field(class, FIRST_LINE, 0, c),
        SOUTH => field(class, LAST_LINE, 0, c),
        WEST | EAST => {
            field(
                class,
                if slot == WEST { FIRST_ITEM } else { LAST_ITEM },
                0,
                c,
            );
            field(
                class,
                if slot == WEST { LAST_ITEM } else { FIRST_ITEM },
                0,
                c,
            );
            c.extend([LocalGet(ltr), TypedSelect(PAYLOAD)]);
        }
        _ => unreachable!(),
    };
    field(class, slot, 0, c);
    if slot != CENTER {
        relative(c);
        relative(c);
        c.extend([RefIsNull, TypedSelect(PAYLOAD)]);
    }
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Add(false) => {
                nonnull(1, l, c);
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.runtime_string())),
                    I32Or,
                    I32Eqz,
                    If(E),
                ]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                c.push(End);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(1),
                    Call(virtual_call(OWNER, "addLayoutComponent", LEGACY, l)?),
                ]);
            }
            Self::Add(true) | Self::Lookup(_) => {
                let add = matches!(self, Self::Add(_));
                let target = matches!(self, Self::Lookup(true));
                if add {
                    nonnull(2, l, c);
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(E),
                        literal("Center", l),
                        LocalSet(1),
                        End,
                        Block(E),
                    ]);
                }
                if target {
                    nonnull(1, l, c);
                    orientation(1, l, c)?;
                    c.push(LocalSet(3));
                }
                for (i, &name) in NAMES.iter().enumerate().take(if target { 5 } else { 9 }) {
                    let slot = CENTER + i as u32;
                    c.extend([
                        literal(name, l),
                        LocalGet(if target { 2 } else { 1 }),
                        Call(l.string_equals()),
                        If(E),
                    ]);
                    if add {
                        put(class, 0, slot, LocalGet(2), c);
                        c.extend([I32Const(slot as i32), LocalSet(3), Br(1), End]);
                        continue;
                    } else if target {
                        resolve(class, slot, 3, c);
                    } else {
                        field(class, slot, 0, c);
                    }
                    c.extend([Return, End]);
                }
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::IllegalArgumentException),
                ));
                if add {
                    // Reassign only after validating the constraint. A component
                    // left in two regions is measured and laid out twice.
                    c.push(End);
                    // A standalone layout may retain shared references in an
                    // object stream. Only move children managed by this layout.
                    let component = l.classes.load_builtin(COMPONENT);
                    field(component, PARENT, 2, c);
                    c.extend([LocalTee(4), RefIsNull, If(E), Return, End]);
                    field(component, LAYOUT, 4, c);
                    c.extend([LocalGet(0), RefEq, I32Eqz, If(E), Return, End]);
                    for slot in CENTER..=LAST_ITEM {
                        field(class, slot, 0, c);
                        c.extend([
                            LocalGet(2), RefEq, LocalGet(3), I32Const(slot as i32),
                            I32Ne, I32And, If(E),
                        ]);
                        put(class, 0, slot, NIL, c);
                        c.push(End);
                    }
                    return Ok(vec![ValType::I32, PAYLOAD]);
                }
                if target {
                    return Ok(vec![ValType::I32]);
                }
            }
            Self::Remove => {
                nonnull(1, l, c);
                for slots in [
                    [CENTER, NORTH, SOUTH, EAST, WEST].as_slice(),
                    &[FIRST_LINE, LAST_LINE, FIRST_ITEM, LAST_ITEM],
                ] {
                    c.push(Block(E));
                    for &slot in slots {
                        field(class, slot, 0, c);
                        c.extend([LocalGet(1), RefEq, If(E)]);
                        put(class, 0, slot, NIL, c);
                        c.extend([Br(1), End]);
                    }
                    c.push(End);
                }
            }
            Self::Constraints => {
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
                for (i, &name) in NAMES.iter().enumerate() {
                    field(class, CENTER + i as u32, 0, c);
                    c.extend([LocalGet(1), RefEq, If(E), literal(name, l), Return, End]);
                }
                c.extend([End, NIL]);
            }
            Self::Measure(preferred) => return measure(class, preferred, l, c),
            Self::Arrange => return arrange(class, l, c),
        }
        Ok(vec![])
    }
}

fn visible<R: Read + Seek>(
    class: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.push(Block(E));
    resolve(class, slot, 4, c);
    c.extend([
        LocalTee(2),
        RefIsNull,
        BrIf(0),
        LocalGet(2),
        Call(virtual_call(COMPONENT, "isVisible", "()Z", l)?),
        I32Eqz,
        BrIf(0),
    ]);
    Ok(())
}

fn insets<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<u32> {
    c.extend([
        LocalGet(1),
        Call(virtual_call(
            Builtin::Desktop(Container),
            "getInsets",
            "()Ljava/awt/Insets;",
            l,
        )?),
        LocalSet(3),
    ]);
    Ok(l.classes.load_builtin(point::INSETS))
}

fn measure<R: Read + Seek>(
    class: u32,
    preferred: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    orientation(1, l, c)?;
    c.push(LocalSet(4));
    let dim = l.builtin_instance(point::DIMENSION);
    let size = virtual_call(
        COMPONENT,
        if preferred {
            "getPreferredSize"
        } else {
            "getMinimumSize"
        },
        "()Ljava/awt/Dimension;",
        l,
    )?;
    for slot in [EAST, WEST, CENTER, NORTH, SOUTH] {
        visible(class, slot, l, c)?;
        c.extend([LocalGet(2), Call(size), LocalSet(3)]);
        let axis = u32::from(matches!(slot, NORTH | SOUTH));
        c.push(LocalGet(5 + axis));
        field(dim, axis, 3, c);
        c.push(I32Add);
        if slot != CENTER {
            field(class, axis, 0, c);
            c.push(I32Add);
        }
        c.push(LocalSet(5 + axis));
        field(dim, 1 - axis, 3, c);
        c.extend([LocalGet(6 - axis), I32GtS, If(E)]);
        field(dim, 1 - axis, 3, c);
        c.extend([LocalSet(6 - axis), End, End]);
    }
    let margins = insets(l, c)?;
    for axis in 0..2 {
        c.push(LocalGet(5 + axis));
        field(margins, 1 - axis, 3, c);
        field(margins, 3 - axis, 3, c);
        c.extend([I32Add, I32Add]);
    }
    c.push(StructNew(dim));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}

fn arrange<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    let margins = insets(l, c)?;
    let (left, right, extent) = (5, 7, 9);
    for (axis, name) in ["getWidth", "getHeight"].into_iter().enumerate() {
        let a = axis as u32;
        field(margins, 1 - a, 3, c);
        c.extend([
            LocalSet(left + a),
            LocalGet(1),
            Call(virtual_call(COMPONENT, name, "()I", l)?),
        ]);
        field(margins, 3 - a, 3, c);
        c.extend([I32Sub, LocalSet(right + a)]);
    }
    orientation(1, l, c)?;
    c.push(LocalSet(4));
    let size = virtual_call(COMPONENT, "setSize", "(II)V", l)?;
    let preferred = virtual_call(COMPONENT, "getPreferredSize", "()Ljava/awt/Dimension;", l)?;
    let bounds = virtual_call(COMPONENT, "setBounds", "(IIII)V", l)?;
    let dim = l.builtin_instance(point::DIMENSION);
    let span = |axis, c: &mut Vec<W<'static>>| {
        c.extend([LocalGet(right + axis), LocalGet(left + axis), I32Sub])
    };
    for slot in [NORTH, SOUTH, EAST, WEST, CENTER] {
        visible(class, slot, l, c)?;
        let axis = u32::from(matches!(slot, NORTH | SOUTH));
        let far = matches!(slot, EAST | SOUTH);
        if slot != CENTER {
            // The preferred thickness can depend on the other dimension.
            c.push(LocalGet(2));
            for a in 0..2 {
                if a == axis {
                    c.extend([
                        LocalGet(2),
                        Call(virtual_call(
                            COMPONENT,
                            if a == 0 { "getWidth" } else { "getHeight" },
                            "()I",
                            l,
                        )?),
                    ]);
                } else {
                    span(a, c);
                }
            }
            c.extend([Call(size), LocalGet(2), Call(preferred), LocalSet(3)]);
            field(dim, axis, 3, c);
            c.push(LocalSet(extent));
        }
        c.push(LocalGet(2));
        for a in 0..2 {
            if far && a == axis {
                c.extend([LocalGet(right + a), LocalGet(extent), I32Sub]);
            } else {
                c.push(LocalGet(left + a));
            }
        }
        for a in 0..2 {
            if slot != CENTER && a == axis {
                c.push(LocalGet(extent));
            } else {
                span(a, c);
            }
        }
        c.push(Call(bounds));
        if slot != CENTER {
            let edge = if far { right + axis } else { left + axis };
            c.extend([LocalGet(edge), LocalGet(extent)]);
            field(class, axis, 0, c);
            c.extend([I32Add, if far { I32Sub } else { I32Add }, LocalSet(edge)]);
        }
        c.push(End);
    }
    let mut locals = vec![PAYLOAD; 2];
    locals.extend([ValType::I32; 6]);
    Ok(locals)
}

pub(super) fn region<R: Read + Seek>(
    class: u32,
    node: u32,
    parent: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    if class != l.classes.load_builtin(COMPONENT) {
        c.push(literal("", l));
        return Ok(());
    }
    let result = BlockType::Result(PAYLOAD);
    field(class, PARENT, node, c);
    c.extend([
        LocalTee(parent),
        RefIsNull,
        If(result),
        literal("", l),
        Else,
    ]);
    field(class, LAYOUT, parent, c);
    c.extend([
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(OWNER))),
        If(result),
    ]);
    let lookup = virtual_call(OWNER, "getLayoutComponent", LOOKUP, l)?;
    for &name in &NAMES[..5] {
        field(class, LAYOUT, parent, c);
        c.extend([
            LocalGet(parent),
            literal(name, l),
            Call(lookup),
            LocalGet(node),
            RefEq,
            If(result),
            literal(name, l),
            Else,
        ]);
    }
    c.push(literal("Unused", l));
    c.extend([End, End, End, End, End, Else, literal("", l), End, End]);
    Ok(())
}
