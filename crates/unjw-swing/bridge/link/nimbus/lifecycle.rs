//! Listen to the guest look and feel and palette while Nimbus is installed.
use super::*;
const LISTENER: &str = "(Ljava/beans/PropertyChangeListener;)V";
const ENTRY: &str = "java/util/Iterator";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    match m.name.as_str() {
        "<init>" => put!("colors", s::MAP, LocalGet(1)),
        "propertyChange" => {
            locals.extend([PAYLOAD]);
            get!("colors", s::MAP);
            c.extend([
                call!(HASH, "values", "()Ljava/util/Collection;"),
                Call(
                    l.virtual_call(
                        class,
                        &method("java/util/Collection", "iterator", "()Ljava/util/Iterator;"),
                        true,
                    )?
                    .0,
                ),
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                Call(
                    l.virtual_call(class, &method(ENTRY, "hasNext", "()Z"), true)?
                        .0,
                ),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                Call(
                    l.virtual_call(class, &method(ENTRY, "next", "()Ljava/lang/Object;"), true)?
                        .0,
                ),
                call!(nb::derived::COLOR, "rederiveColor", "()V"),
                Br(0),
                End,
                End,
            ]);
        }
        "listen" => {
            locals.push(PAYLOAD);
            get!("listener", nb::TREE_REF);
            c.extend([RefIsNull, I32Eqz, If(EMPTY), Return, End]);
            get!("derivedColors", s::MAP);
            c.extend([RefIsNull, If(EMPTY)]);
            make!(HASH, 1);
            c.push(Drop);
            put!("derivedColors", s::MAP, LocalGet(1));
            let id = l.allocate(class, nb::TREE)?;
            let init = l
                .construct(
                    class,
                    &method(nb::TREE, "<init>", "(Ljava/util/HashMap;)V"),
                    id,
                    id,
                )?
                .context("Nimbus color tree")?;
            c.extend([End, l.new_object(id), LocalTee(1)]);
            get!("derivedColors", s::MAP);
            c.push(Call(init));
            put!("listener", nb::TREE_REF, LocalGet(1));
            c.extend([
                LocalGet(1),
                static_call!(laf::MANAGER, "addPropertyChangeListener", LISTENER),
                static_call!(laf::MANAGER, "getDefaults", laf::GET_DEFAULTS),
                LocalGet(1),
                call!(laf::DEFAULTS, "addPropertyChangeListener", LISTENER),
            ]);
        }
        "uninitialize" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(laf::SYNTH, "uninitialize", "()V"), false)?
                        .0,
                ),
            ]);
            get!("listener", nb::TREE_REF);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                static_call!(laf::MANAGER, "removePropertyChangeListener", LISTENER),
                static_call!(laf::MANAGER, "getDefaults", laf::GET_DEFAULTS),
                LocalGet(1),
                call!(laf::DEFAULTS, "removePropertyChangeListener", LISTENER),
            ]);
            put!("listener", nb::TREE_REF, RefNull(NULL_REF));
        }
        _ => bail!("unrecognized Nimbus lifecycle operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
