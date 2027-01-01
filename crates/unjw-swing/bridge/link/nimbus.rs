//! Nimbus look and feel, guest style factory and custom states.
#![allow(unused_macros)]
use super::synth::ops;
use super::*;
use unjw_swing::api::{laf, nimbus as nb, resources, synth as s};
const STRING: &str = "java/lang/String";
const COMPONENT: &str = "javax/swing/JComponent";
const COLOR: &str = "java/awt/Color";
const HASH: &str = "java/util/HashMap";
const EMPTY: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const READ: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const CLIENT: &str = "getClientProperty";
const BOOLEAN: &str = "java/lang/Boolean";
const INSETS: &str = "java/awt/Insets";
mod defaults;
mod factory;
mod selectors;
pub(super) use defaults::palette_entry;
mod artwork;
mod derived;
mod effect;
mod font;
mod lifecycle;
mod overrides;
mod painter;
mod region;
pub(super) use artwork::emit;
mod style;

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if n == nb::effect::CACHE {
        return effect::bind(l, class, m);
    }
    if n == nb::TREE || (n == laf::NIMBUS && matches!(k, "listen" | "uninitialize")) {
        return lifecycle::bind(l, class, m);
    }
    if matches!(k, "getDefaults" | "installPalette") {
        return defaults::bind(l, class, m);
    }
    if matches!(n, nb::artwork::BUILTIN | nb::artwork::ICON) {
        return artwork::bind(l, class, m);
    }
    if matches!(n, nb::derived::COLOR | nb::derived::RESOURCE)
        || k == "getDerivedColor" && m.descriptor == nb::DERIVE
    {
        return derived::bind(l, class, m);
    }
    if matches!(n, nb::region::BASE | nb::region::CTX) {
        return region::bind(l, class, m);
    }
    if n == nb::PAINTER_IMPL {
        return painter::bind(l, class, m);
    }
    if matches!(k, "overrideEntry" | "lookupOverride") {
        return overrides::bind(l, class, m);
    }
    if n == nb::STYLE && matches!(k, "getFont" | "getFontForState") {
        return font::bind(l, class, m);
    }
    if k == "synthValue" {
        return super::synth::bind(l, class, m);
    }
    if n == nb::STYLE && k != "<init>" {
        return style::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    match (n, k) {
        (nb::STATE, "<init>") => put!("name", s::STR, LocalGet(1)),
        (nb::STATE, "toString") => get!("name", s::STR),
        (nb::STYLE, "<init>") => put!("prefix", s::STR, LocalGet(1)),
        (nb::FACTORY, "visit") => return selectors::bind(l, class, m),
        (nb::FACTORY, _) | (laf::NIMBUS, "initialize" | "register") => {
            return factory::bind(l, class, m);
        }
        (laf::NIMBUS, "shouldUpdateStyleOnAncestorChanged") => c.push(I32Const(1)),
        (laf::NIMBUS, "shouldUpdateStyleOnEvent") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    laf::GET_TEXT
                ),
                LocalSet(2),
            ]);
            for key in [
                "name",
                "ancestor",
                "Nimbus.Overrides",
                "Nimbus.Overrides.InheritDefaults",
                "JComponent.sizeVariant",
            ] {
                c.extend([LocalGet(2), lit!(key), RefEq, If(EMPTY)]);
                get!("overrideCache", nb::WEAK_REF);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                get!("overrideCache", nb::WEAK_REF);
                c.extend([
                    LocalGet(1),
                    call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                    call!("java/util/WeakHashMap", "remove", READ),
                    Drop,
                    End,
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(laf::SYNTH, k, &m.descriptor), false)?
                        .0,
                ),
            ]);
        }
        (laf::NIMBUS, "getStyle") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                static_call!(laf::SYNTH, k, s::STYLE_FOR),
                RefCastNullable(HeapType::Concrete(l.classes.load(nb::STYLE)?)),
            ]);
        }
        (laf::NIMBUS, "getDerivedColor") => {
            let idx = if m.descriptor == nb::BLEND { 5 } else { 4 };
            locals.extend([I, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(COLOR, "getRGB", "()I"),
                LocalGet(2),
                call!(COLOR, "getRGB", "()I"),
                LocalGet(3),
                Call(l.import(Import::SwingNimbusBlend)),
            ]);
            let id = l.allocate(class, COLOR)?;
            let sig = "(I)V";
            let init = l
                .construct(class, &method(COLOR, "<init>", sig), id, id)?
                .context("Nimbus color")?;
            c.extend([
                LocalSet(idx),
                l.new_object(id),
                LocalTee(idx + 1),
                LocalGet(idx),
            ]);
            c.extend([
                Call(init),
                if idx == 4 {
                    I32Const(1)
                } else {
                    LocalGet(idx - 1)
                },
                If(EMPTY),
            ]);
            let id = l.allocate(class, resources::COLOR)?;
            let init = l
                .construct(
                    class,
                    &method(resources::COLOR, "<init>", "(Ljava/awt/Color;)V"),
                    id,
                    id,
                )?
                .context("Nimbus UI color")?;
            c.extend([
                l.new_object(id),
                LocalTee(idx + 2),
                LocalGet(idx + 1),
                Call(init),
                LocalGet(idx + 2),
                Return,
                End,
                LocalGet(idx + 1),
            ]);
        }
        _ => bail!("unknown Nimbus operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
