//! Window enumeration includes undisplayable windows while Java code retains
//! them. Only peers (including hidden ones) belong in the strong display list.
use super::*;
use crate::wasm::bytecode::{collections::constructor, references};

const WEAK: Builtin = Builtin::Reference(references::Class::Weak);
const ENTRIES: &str = "[Ljava/lang/ref/WeakReference;";
const SCAN: [ValType; 4] = [ValType::I32, ValType::I32, PAYLOAD, PAYLOAD];

// Compact in creation order, taking one strong reference per iteration.
// The body never calls application code or mutates the registry.
fn visit<R: Read + Seek>(
    d: Display,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
    live: impl FnOnce(u32, &mut Vec<W<'static>>),
) -> Result<()> {
    let entries = l.classes.load(ENTRIES)?;
    let reference = l.classes.load_builtin(WEAK);
    let (read, write, weak, node) = (base, base + 1, base + 2, base + 3);
    c.extend([
        Block(E), Loop(E),
        LocalGet(read), GlobalGet(d.window_count), I32GeU, BrIf(1),
        GlobalGet(d.windows), cast(entries), LocalGet(read), ArrayGet(entries),
        LocalSet(weak),
    ]);
    references::referent(reference, weak, l, c);
    c.extend([
        LocalTee(node), RefIsNull, I32Eqz, If(E),
        LocalGet(read), LocalGet(write), I32Ne, If(E),
        GlobalGet(d.windows), cast(entries), LocalGet(write), LocalGet(weak), ArraySet(entries),
        End,
        LocalGet(write), I32Const(1), I32Add, LocalSet(write),
    ]);
    live(node, c);
    c.extend([
        End,
        LocalGet(read), I32Const(1), I32Add, LocalSet(read), Br(0), End, End,
        LocalGet(write), LocalGet(read), I32LtU, If(E),
        GlobalGet(d.windows), cast(entries), LocalGet(write), NIL,
        LocalGet(read), LocalGet(write), I32Sub, ArrayFill(entries),
        LocalGet(write), GlobalSet(d.window_count), End,
        NIL, LocalSet(node),
    ]);
    Ok(())
}

pub(in super::super) fn register<R: Read + Seek>(
    d: Display,
    base: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let entries = l.classes.load(ENTRIES)?;
    let win = l.classes.load_builtin(WIN);
    let (weak, init) = constructor(win, WEAK, "(Ljava/lang/Object;)V", l)?;
    let tmp = base + 2;
    c.extend([
        GlobalGet(d.windows), RefIsNull, If(E),
        I32Const(8), ArrayNewDefault(entries), GlobalSet(d.windows),
        Else,
        GlobalGet(d.window_count), GlobalGet(d.windows), cast(entries), ArrayLen, I32Eq, If(E),
    ]);
    // Reclaim dead entries even if windows are constructed but never shown.
    visit(d, base, l, c, |_, _| {})?;
    c.extend([
        GlobalGet(d.window_count), GlobalGet(d.windows), cast(entries), ArrayLen, I32Eq, If(E),
        GlobalGet(d.window_count), I32Const(2), I32Mul, ArrayNewDefault(entries), LocalTee(tmp), cast(entries),
        I32Const(0), GlobalGet(d.windows), cast(entries), I32Const(0), GlobalGet(d.window_count),
        ArrayCopy { array_type_index_dst: entries, array_type_index_src: entries },
        LocalGet(tmp), GlobalSet(d.windows), End, End, End,
        StructNewDefault(weak), LocalTee(tmp), LocalGet(0), Call(init),
        GlobalGet(d.windows), cast(entries), GlobalGet(d.window_count), LocalGet(tmp), ArraySet(entries),
        GlobalGet(d.window_count), I32Const(1), I32Add, GlobalSet(d.window_count),
    ]);
    Ok(SCAN.to_vec())
}

// Rebuild in creation order, including after a previously disposed window
// is shown again. Snapshot before unlinking anything: the old display list
// may be the only strong reference to a visible or hidden peer.
pub(in super::super) fn update_peers<R: Read + Seek>(
    d: Display,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let win = l.classes.load_builtin(WIN);
    let component = l.classes.load_builtin(COMPONENT);
    let windows = l.classes.load("[Ljava/awt/Window;")?;
    let snapshot = static_call(component, WIN, "getWindows", "()[Ljava/awt/Window;", l)?;
    // Reuse hierarchy::peer's scratch locals between child notifications.
    let (array, index, node, tail) = (1, 2, 3, 5);
    c.extend([
        LocalGet(0), RefTestNonNull(HeapType::Concrete(win)), If(E),
        Call(snapshot), LocalSet(array),
        GlobalGet(d.applet_root), LocalTee(tail), GlobalSet(d.roots),
        I32Const(0), LocalSet(index),
        Block(E), Loop(E),
        LocalGet(index), LocalGet(array), cast(windows), ArrayLen, I32GeU, BrIf(1),
        LocalGet(array), cast(windows), LocalGet(index), ArrayGet(windows), LocalSet(node),
    ]);
    field(win, hierarchy::PEER, node, c);
    c.extend([If(E), LocalGet(tail), RefIsNull, If(E), LocalGet(node), GlobalSet(d.roots), Else]);
    put(component, tail, NEXT, LocalGet(node), c);
    c.extend([End, LocalGet(node), LocalSet(tail), Else]);
    put(win, node, NEXT, NIL, c);
    c.extend([
        End, LocalGet(index), I32Const(1), I32Add, LocalSet(index), Br(0), End, End,
        LocalGet(tail), RefIsNull, I32Eqz, If(E),
    ]);
    put(component, tail, NEXT, NIL, c);
    c.extend([End, NIL, LocalSet(tail), NIL, LocalSet(node), NIL, LocalSet(array), End]);
    Ok(())
}

pub(super) fn list<R: Read + Seek>(
    filter: Filter,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let frames = matches!(filter, Filter::Frames);
    let ty = l.classes.load(if frames { "[Ljava/awt/Frame;" } else { "[Ljava/awt/Window;" })?;
    let Some(d) = l.browser else {
        c.extend([I32Const(0), ArrayNewDefault(ty)]);
        return Ok(vec![]);
    };
    let win = l.classes.load_builtin(WIN);
    let frame = l.classes.load_builtin(Builtin::Desktop(Frame));
    let array = u32::from(matches!(filter, Filter::Owned));
    let count = array + 1;
    c.extend([GlobalGet(d.window_count), ArrayNewDefault(ty), LocalSet(array)]);
    visit(d, count + 1, l, c, |node, c| {
        match filter {
            Filter::All => {}
            Filter::Frames => c.extend([LocalGet(node), RefTestNonNull(HeapType::Concrete(frame)), If(E)]),
            Filter::Owned | Filter::Ownerless => {
                field(win, OWNER, node, c);
                if matches!(filter, Filter::Owned) {
                    c.extend([LocalGet(0), RefEq]);
                } else {
                    c.push(RefIsNull);
                }
                c.push(If(E));
            }
        }
        c.extend([
            LocalGet(array), cast(ty), LocalGet(count), LocalGet(node), ArraySet(ty),
            LocalGet(count), I32Const(1), I32Add, LocalSet(count),
        ]);
        if !matches!(filter, Filter::All) {
            c.push(End);
        }
    })?;
    // Trim the strong snapshot without another weak read across a GC.
    let result = count + 3;
    c.extend([
        LocalGet(count), LocalGet(array), cast(ty), ArrayLen, I32Eq,
        If(BlockType::Result(PAYLOAD)), LocalGet(array), Else,
        LocalGet(count), ArrayNewDefault(ty), LocalTee(result), cast(ty),
        I32Const(0), LocalGet(array), cast(ty), I32Const(0), LocalGet(count),
        ArrayCopy { array_type_index_dst: ty, array_type_index_src: ty },
        LocalGet(result), End,
    ]);
    Ok([PAYLOAD, ValType::I32].into_iter().chain(SCAN).collect())
}
