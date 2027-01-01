//! Metal file filter and directory combo models retain guest objects.
use super::*;
use unjw_swing::api::{
    combo, component::LABEL, filechooser::widget::metal as spec, jlist, list as list_api,
};
mod components;
mod path;
mod synth;
use unjw_swing::api::filechooser::widget::metal::synth as themed;
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let kind = themed::kind(n);
    let synth = themed::handles(n, k);
    let owner = if synth { themed::OWNER } else { spec::OWNER };
    let delegate = if synth { SYNTH } else { METAL };
    let factory = if synth { SYNTH_IMPL } else { METAL };
    let factories: &[(&str, &str, &str)] = if synth {
        &themed::FACTORIES
    } else {
        &spec::FACTORIES
    };
    if synth && kind == n && k != "directoryCombo" && !factories.iter().any(|i| i.0 == k) {
        return synth::bind(l, class, m);
    }
    if spec::components::handles(n, k) {
        return components::bind(l, class, m);
    }
    if k == "addItem" {
        return path::bind(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($name:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $name, $ty)?),
            ])
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! chooser {
        () => {{
            get!("this$0", owner);
            c.push(call!(
                BASIC,
                "getFileChooser",
                "()Ljavax/swing/JFileChooser;"
            ));
        }};
    }
    macro_rules! fire {
        () => {
            c.extend([
                LocalGet(0),
                LocalGet(0),
                I32Const(-1),
                I32Const(-1),
                call!(list_api::BASE, "fireContentsChanged", list_api::FIRE_DESC),
            ])
        };
    }
    macro_rules! init{($t:expr,$sig:expr,$i:expr $(,$v:expr)*)=>{{
 let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$sig),id,id)?.context("file combo")?;
 c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);}};}
    match k {
        "directoryCombo" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("directoryComboBox", combo::BOX_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                LocalGet(0),
                LocalGet(0),
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                call!(factory, factories[0].0, factories[0].2),
                LocalSet(2),
            ]);
            init!(combo::BOX, "(Ljavax/swing/ComboBoxModel;)V", 1, LocalGet(2));
            put!("directoryComboBox", combo::BOX_TYPE, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        "createFilterComboBoxRenderer" if synth => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("filterComboBox", combo::BOX_TYPE);
            c.extend([
                call!(
                    combo::BOX,
                    "getRenderer",
                    "()Ljavax/swing/ListCellRenderer;"
                ),
                LocalSet(1),
            ]);
            init!(
                themed::RENDERER,
                themed::RENDERER_INIT,
                2,
                LocalGet(0),
                LocalGet(1)
            );
            c.push(LocalGet(2));
        }
        _ if n == factory => {
            let ty = factories
                .iter()
                .find(|i| i.0 == k)
                .context("chooser factory")?
                .1;
            let i = l.signature(d)?.params.len() as u32 + 1;
            locals.push(PAYLOAD);
            init!(
                ty,
                if synth { themed::IMPL_INIT } else { spec::INIT },
                i,
                LocalGet(0)
            );
            c.push(LocalGet(i));
        }
        "<init>" if n == themed::RENDERER => put!("delegate", themed::DELEGATE, LocalGet(2)),
        "<init>" => {
            let parent = spec::parent(kind);
            let id = l.classes.load(parent)?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        parent,
                        "<init>",
                        if kind == spec::ACTION {
                            SET_TEXT
                        } else {
                            "()V"
                        },
                    ),
                    id,
                    class,
                )?
                .context("Metal file combo parent")?;
            c.push(LocalGet(0));
            if kind == spec::ACTION {
                c.push(lit!("DirectoryComboBoxAction"));
            }
            c.push(Call(ctor));
            put!("this$0", owner, LocalGet(1));
            if kind == spec::FILTER_MODEL {
                c.extend([LocalGet(0), cast(class)]);
                chooser!();
                c.extend([
                    call!(CHOOSER, "getChoosableFileFilters", GET_FILTERS),
                    store(class, slot(l, class, m, n, "filters", FILTERS)?),
                ]);
            } else if kind == spec::DIRECTORY {
                locals.push(PAYLOAD);
                init!(VECTOR, "()V", 2);
                put!("directories", LIST, LocalGet(2));
                c.push(LocalGet(0));
                chooser!();
                c.extend([
                    call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                    call!(n, "addItem", SET_FILE),
                ]);
            }
        }
        "actionPerformed" => {
            locals.push(PAYLOAD);
            get!("this$0", owner);
            c.extend([
                call!(delegate, "directoryCombo", spec::COMBO),
                LocalTee(2),
                call!(combo::BOX, "hidePopup", "()V"),
            ]);
            chooser!();
            c.extend([
                LocalGet(2),
                call!(combo::BOX, "getSelectedItem", spec::OBJ),
                call!(CHOOSER, "setCurrentDirectory", SET_FILE),
            ]);
        }
        "getListCellRendererComponent" if n == themed::RENDERER && d == jlist::RENDER => {
            c.extend((0..=5).map(LocalGet));
            c.push(call!(n, k, themed::FILTER_RENDER));
        }
        "getListCellRendererComponent" if n == themed::RENDERER => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("delegate", themed::DELEGATE);
            c.extend((1..=5).map(LocalGet));
            c.extend([
                Call(
                    l.virtual_call(
                        class,
                        &method("javax/swing/ListCellRenderer", k, jlist::RENDER),
                        true,
                    )?
                    .0,
                ),
                LocalSet(6),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(FILTER, "getDescription", GET_TEXT),
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                LocalGet(7),
                call!(LABEL, "setText", SET_TEXT),
                End,
                End,
                LocalGet(6),
            ]);
        }
        "getListCellRendererComponent" => {
            c.extend((0..=5).map(LocalGet));
            c.extend([
                Call(
                    l.special_call(class, &method(jlist::RENDERER, k, jlist::RENDER), false)?
                        .0,
                ),
                Drop,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(
                    if n == themed::DIR_RENDERER {
                        FILE
                    } else {
                        FILTER
                    },
                )?)),
                If(E),
                LocalGet(0),
                LocalGet(2),
                call!(
                    if n == themed::DIR_RENDERER {
                        FILE
                    } else {
                        FILTER
                    },
                    if n == themed::DIR_RENDERER {
                        "getName"
                    } else {
                        "getDescription"
                    },
                    GET_TEXT
                ),
                call!(LABEL, "setText", SET_TEXT),
                End,
                LocalGet(0),
            ]);
        }
        "getDepth" => {
            locals.push(PAYLOAD);
            let ints = l.classes.load("[I")?;
            get!("depths", "[I");
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                LocalGet(2),
                cast(ints),
                ArrayLen,
                I32GeU,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(2),
                cast(ints),
                LocalGet(1),
                ArrayGet(ints),
            ]);
        }
        "getElementAt" | "getSize" if kind == spec::DIRECTORY => {
            get!("directories", LIST);
            if k == "getSize" {
                c.push(call!(VECTOR, "size", "()I"));
            } else {
                c.extend([LocalGet(1), call!(VECTOR, "elementAt", spec::AT)]);
            }
        }
        "getSelectedItem" if kind == spec::DIRECTORY => get!("selectedDirectory", FILE_TYPE),
        "setSelectedItem" => {
            if kind == spec::DIRECTORY {
                put!("selectedDirectory", FILE_TYPE, LocalGet(1));
            } else {
                c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
                chooser!();
                c.extend([LocalGet(1), call!(CHOOSER, "setFileFilter", SET_FILTER)]);
            }
            fire!();
        }
        "propertyChange" => {
            let event = "java/beans/PropertyChangeEvent";
            for prop in [CHANGED, "fileFilterChanged"] {
                c.extend([
                    lit!(prop),
                    LocalGet(1),
                    call!(event, "getPropertyName", GET_TEXT),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                ]);
                if prop == CHANGED {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        call!(event, "getNewValue", spec::OBJ),
                        store(class, slot(l, class, m, n, "filters", FILTERS)?),
                    ]);
                }
                fire!();
                c.extend([Return, End]);
            }
        }
        "getSize" => {
            get!("filters", FILTERS);
            c.extend([RefIsNull, If(E), I32Const(0), Return, End]);
            get!("filters", FILTERS);
            c.extend([cast(l.classes.load(FILTERS)?), ArrayLen]);
        }
        "getElementAt" => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(n, "getSize", "()I"),
                I32GeS,
                If(E),
            ]);
            chooser!();
            c.extend([call!(CHOOSER, "getFileFilter", GET_FILTER), Return, End]);
            get!("filters", FILTERS);
            let arr = l.classes.load(FILTERS)?;
            c.extend([cast(arr), LocalGet(1), ArrayGet(arr)]);
        }
        "getSelectedItem" => {
            locals.extend([PAYLOAD, INT]);
            chooser!();
            c.extend([
                call!(CHOOSER, "getFileFilter", GET_FILTER),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(0),
                call!(n, "getSize", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(n, "getElementAt", spec::AT),
                LocalGet(1),
                RefEq,
                If(E),
                LocalGet(1),
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            chooser!();
            c.extend([
                LocalGet(1),
                call!(CHOOSER, "addChoosableFileFilter", SET_FILTER),
                End,
            ]);
            chooser!();
            c.push(call!(CHOOSER, "getFileFilter", GET_FILTER));
        }
        _ => bail!("Metal file chooser model {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
