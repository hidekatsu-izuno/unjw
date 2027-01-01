//! Shared Nimbus styles are keyed by prefix. Overrides belong to one
//! component and region, with weak keys so removing a widget can release it.
use super::*;
const WEAK: &str = "java/util/WeakHashMap";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const LIST: &str = "java/util/ArrayList";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    ops!(l, class, m, n, c);
    let k = m.name.as_str();
    if k == "register" || k == "getStyle" {
        c.extend([
            LocalGet(1),
            RefIsNull,
            LocalGet(2),
            RefIsNull,
            I32Or,
            If(EMPTY),
        ]);
        let msg = if k == "register" {
            "Neither Region nor Prefix may be null"
        } else {
            "Neither comp nor r may be null"
        };
        exceptions::throw_new_with_message(
            l.exception(Builtin::IllegalArgumentException),
            lit!(msg),
            &mut c,
        );
        c.push(End);
    }
    match k {
        "register" | "initialize" => {
            if k == "initialize" {
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(class, &method(laf::SYNTH, k, "()V"), false)?
                            .0,
                    ),
                ]);
            }
            let idx = if k == "register" { 3 } else { 1 };
            locals.push(PAYLOAD);
            get!("prefixes", s::MAP);
            c.extend([RefIsNull, If(EMPTY)]);
            make!(HASH, idx);
            c.push(Drop);
            put!("prefixes", s::MAP, LocalGet(idx));
            make!(WEAK, idx);
            c.push(Drop);
            put!("overrideCache", nb::WEAK_REF, LocalGet(idx));
            c.push(End);
            if k == "register" {
                get!("prefixes", s::MAP);
                c.extend([
                    LocalGet(1),
                    call!(HASH, "get", READ),
                    LocalTee(3),
                    RefIsNull,
                    If(EMPTY),
                ]);
                make!(LIST, 3);
                c.push(Drop);
                get!("prefixes", s::MAP);
                c.extend([
                    LocalGet(1),
                    LocalGet(3),
                    call!(HASH, "put", PUT),
                    Drop,
                    End,
                    LocalGet(3),
                    LocalGet(2),
                    call!(LIST, "contains", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(2),
                    call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                    End,
                ]);
            } else {
                let id = l.allocate(class, nb::FACTORY)?;
                let init = l
                    .construct(
                        class,
                        &method(nb::FACTORY, "<init>", nb::FACTORY_INIT),
                        id,
                        id,
                    )?
                    .context("Nimbus style factory")?;
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(class, &method(laf::SYNTH, k, "()V"), false)?
                            .0,
                    ),
                    l.new_object(id),
                    LocalTee(1),
                ]);
                get!("prefixes", s::MAP);
                get!("overrideCache", nb::WEAK_REF);
                c.extend([
                    Call(init),
                    LocalGet(1),
                    static_call!(
                        laf::SYNTH,
                        "setStyleFactory",
                        "(Ljavax/swing/plaf/synth/SynthStyleFactory;)V"
                    ),
                    LocalGet(0),
                    Call(l.special_call(class, &method(n, "listen", "()V"), false)?.0),
                ]);
            }
        }
        "<init>" => {
            put!("prefixes", s::MAP, LocalGet(1));
            put!("overrideCache", nb::WEAK_REF, LocalGet(2));
            locals.push(PAYLOAD);
            make!(HASH, 3);
            c.push(Drop);
            put!("shared", s::MAP, LocalGet(3));
        }
        "getStyle" => {
            // 3 prefix, 4 registry/cache, 5 cache key, 6 name or style
            locals.extend([PAYLOAD; 4]);
            c.extend([
                LocalGet(2),
                call!(s::REGION, "getName", laf::GET_TEXT),
                LocalSet(3),
            ]);
            c.push(LocalGet(1));
            get!("prefixes", s::MAP);
            c.extend([
                LocalGet(2),
                call!(HASH, "get", READ),
                LocalGet(3),
                call!(STRING, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
                RefFunc(l.call(class, &method(n, "visit", nb::VISIT), false)?),
                Call(l.import(Import::SwingNimbusPrefix)),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(6),
                LocalSet(3),
                End,
                LocalGet(1),
                lit!("Nimbus.Overrides"),
                call!(COMPONENT, CLIENT, READ),
                RefIsNull,
                If(EMPTY),
            ]);
            get!("shared", s::MAP);
            c.extend([LocalSet(4), LocalGet(3), LocalSet(5), Else]);
            get!("overrideCache", nb::WEAK_REF);
            c.extend([
                LocalGet(1),
                call!(WEAK, "get", READ),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
            ]);
            make!(HASH, 4);
            c.push(Drop);
            get!("overrideCache", nb::WEAK_REF);
            c.extend([
                LocalGet(1),
                LocalGet(4),
                call!(WEAK, "put", PUT),
                Drop,
                End,
                LocalGet(2),
                LocalSet(5),
                End,
                LocalGet(4),
                LocalGet(5),
                call!(HASH, "get", READ),
                LocalTee(6),
                RefIsNull,
                If(EMPTY),
            ]);
            let id = l.allocate(class, nb::STYLE)?;
            let init = l
                .construct(class, &method(nb::STYLE, "<init>", nb::PREFIX), id, id)?
                .context("Nimbus style")?;
            c.extend([
                Call(l.initialize(id)),
                l.new_object(id),
                LocalTee(6),
                LocalGet(3),
                Call(init),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                call!(HASH, "put", PUT),
                Drop,
                End,
                LocalGet(6),
            ]);
        }
        _ => bail!("unrecognized Nimbus factory operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
