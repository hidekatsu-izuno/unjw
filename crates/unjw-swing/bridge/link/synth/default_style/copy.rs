//! Copy constructors and overlays. The receiver supplies non-null values.
//! Merged states move behind unmodified entries so they win mask ties.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let clone = k == "clone";
    let overlay = k == "addTo";
    let info = n == INFO;
    let (src, dst) = if k == "<init>" { (1, 0) } else { (0, 1) };
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! read {
        ($id:expr,$k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, $id, &mut c)
        };
    }
    macro_rules! write {
        ($k:expr,$d:expr,$value:expr) => {
            c.extend([
                LocalGet(dst),
                cast(class),
                $value,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    if clone {
        locals.push(PAYLOAD);
        let ty = l.allocate(class, n)?;
        let desc = if info { api::STATE } else { api::STYLE_DESC };
        let init = l
            .construct(class, &method(n, "<init>", &format!("({desc})V")), ty, ty)?
            .context("Synth style copy")?;
        c.extend([l.new_object(ty), LocalTee(dst), LocalGet(src), Call(init)]);
        if !info {
            // clone() retains the same Insets reference, unlike the copy constructor.
            read!(src, "insets", api::INSETS);
            locals.push(PAYLOAD);
            c.push(LocalSet(2));
            write!("insets", api::INSETS, LocalGet(2));
        }
        c.extend([LocalGet(dst), End]);
        return Ok(Body::new(locals, c));
    }
    let (value, original, source, target, tmp, current, output) = (2, 3, 4, 5, 6, 7, 8);
    let (i, j, count, offset, bound) = (9, 10, 11, 12, 13);
    locals.extend([PAYLOAD; 7]);
    locals.extend([I; 5]);
    if info {
        if !overlay {
            read!(src, "state", "I");
            c.push(LocalSet(i));
            write!("state", "I", LocalGet(i));
        }
    } else {
        read!(src, "opaque", "Z");
        c.push(LocalSet(i));
        write!("opaque", "Z", LocalGet(i));
    }
    for &(key, _, ty) in if info {
        &api::INFO_FIELDS[..]
    } else {
        &api::FIELDS[..]
    } {
        if matches!(key, "states" | "colors" | "opaque" | "state" | "data") {
            continue;
        }
        read!(src, key, ty);
        c.extend([LocalTee(value), RefIsNull, I32Eqz, If(E)]);
        if key == "insets" && !overlay {
            c.extend([
                LocalGet(value),
                call!(INSETS, "clone", CLONE),
                LocalSet(value),
            ]);
        }
        write!(key, ty, LocalGet(value));
        c.push(End);
    }
    if !info && !overlay {
        for (name, ty) in [("xml", "[C"), ("resourceBase", s::image::CLASS)] {
            read!(src, name, ty);
            c.push(LocalSet(value));
            write!(name, ty, LocalGet(value));
        }
    }
    read!(src, "data", api::DATA);
    c.extend([LocalTee(value), RefIsNull, I32Eqz, If(E)]);
    read!(dst, "data", api::DATA);
    c.extend([LocalTee(original), RefIsNull, If(E)]);
    make!(HASH, original);
    c.push(W::Drop);
    write!("data", api::DATA, LocalGet(original));
    c.extend([
        End,
        LocalGet(original),
        LocalGet(value),
        Call(
            l.virtual_call(class, &method(MAP, "putAll", "(Ljava/util/Map;)V"), true)?
                .0,
        ),
        End,
    ]);
    let (key, ty) = if info {
        ("colors", api::COLORS_REF)
    } else {
        ("states", api::STATES)
    };
    let arr = l.classes.load(ty)?;
    macro_rules! at {
        ($array:expr,$idx:expr) => {
            c.extend([LocalGet($array), cast(arr), LocalGet($idx)])
        };
    }
    macro_rules! len {
        ($array:expr) => {
            c.extend([LocalGet($array), cast(arr), ArrayLen])
        };
    }
    macro_rules! copy {
        ($from:expr,$to:expr,$count:expr) => {
            c.extend([
                LocalGet($to),
                cast(arr),
                I32Const(0),
                LocalGet($from),
                cast(arr),
                I32Const(0),
                LocalGet($count),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
            ])
        };
    }
    macro_rules! backwards {
        ($idx:expr) => {
            c.extend([
                Block(E),
                Loop(E),
                LocalGet($idx),
                I32Eqz,
                BrIf(1),
                LocalGet($idx),
                I32Const(1),
                I32Sub,
                LocalSet($idx),
            ])
        };
    }
    read!(src, key, ty);
    c.extend([LocalTee(source), RefIsNull, I32Eqz, If(E)]);
    len!(source);
    c.push(LocalSet(count));
    read!(dst, key, ty);
    c.extend([
        LocalTee(target),
        RefIsNull,
        If(E),
        LocalGet(count),
        l.new_array(arr),
        LocalSet(target),
    ]);
    write!(key, ty, LocalGet(target));
    if info {
        copy!(source, target, count);
        c.push(Else);
        len!(target);
        c.extend([
            LocalTee(bound),
            LocalGet(count),
            I32LtU,
            If(E),
            LocalGet(count),
            l.new_array(arr),
            LocalSet(output),
        ]);
        copy!(target, output, bound);
        write!(key, ty, LocalGet(output));
        c.extend([LocalGet(output), LocalSet(target), End]);
        backwards!(count);
        at!(source, count);
        c.extend([ArrayGet(arr), LocalTee(value), RefIsNull, I32Eqz, If(E)]);
        at!(target, count);
        c.extend([LocalGet(value), ArraySet(arr), End, Br(0), End, End, End]);
    } else {
        backwards!(count);
        at!(source, count);
        c.extend([ArrayGet(arr), LocalTee(value), RefIsNull, I32Eqz, If(E)]);
        at!(target, count);
        c.extend([
            LocalGet(value),
            call!(INFO, "clone", CLONE),
            ArraySet(arr),
            End,
            Br(0),
            End,
            End,
            Else,
        ]);
        len!(target);
        c.extend([
            LocalTee(bound),
            LocalGet(count),
            I32Add,
            l.new_array(arr),
            LocalSet(output),
            LocalGet(bound),
            LocalSet(offset),
        ]);
        backwards!(count);
        at!(source, count);
        c.extend([
            ArrayGet(arr),
            LocalSet(current),
            LocalGet(bound),
            LocalSet(j),
            Block(E),
        ]);
        backwards!(j);
        at!(target, j);
        c.extend([
            ArrayGet(arr),
            LocalTee(value),
            call!(INFO, "getComponentState", "()I"),
            LocalGet(current),
            call!(INFO, "getComponentState", "()I"),
            I32Ne,
            BrIf(0),
            LocalGet(bound),
            I32Const(1),
            I32Sub,
            LocalSet(bound),
        ]);
        at!(target, bound);
        c.extend([ArrayGet(arr), LocalSet(tmp)]);
        at!(target, bound);
        c.extend([
            LocalGet(current),
            LocalGet(value),
            call!(INFO, "addTo", &format!("({}){}", api::STATE, api::STATE)),
            ArraySet(arr),
        ]);
        at!(target, j);
        c.extend([LocalGet(tmp), ArraySet(arr), Br(2), End, End]);
        at!(output, offset);
        c.extend([
            LocalGet(current),
            call!(INFO, "clone", CLONE),
            ArraySet(arr),
            LocalGet(offset),
            I32Const(1),
            I32Add,
            LocalSet(offset),
            End,
            Br(0),
            End,
            End,
        ]);
        len!(target);
        c.extend([LocalTee(i), LocalGet(offset), I32LtU, If(E)]);
        copy!(target, output, i);
        c.extend([LocalGet(offset), l.new_array(arr), LocalSet(target)]);
        copy!(output, target, offset);
        write!(key, ty, LocalGet(target));
        c.extend([End, End]);
    }
    c.push(End);
    if overlay {
        c.push(LocalGet(dst));
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
