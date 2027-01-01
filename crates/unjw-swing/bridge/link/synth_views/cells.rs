use super::*;
use unjw_swing::api::{
    component::ICON_TYPE,
    editor::DEFAULT,
    synth_views::cells as spec,
    tree_widget::{
        default_editor as ed,
        renderer::{LABEL_RENDERER, READ_RENDERER},
    },
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! init{($ty:expr,$init:expr,$i:expr $(,$args:expr)*)=>{{
 let id=l.allocate(class,$ty)?;let ctor=l.construct(class,&method($ty,"<init>",$init),id,id)?.context("Synth cell constructor")?;
 c.extend([l.new_object(id),LocalTee($i),$($args,)*Call(ctor)]);}};}
    match k {
        "<init>" if n == spec::ICON => {
            for (id, name, ty) in [(1, "this$0", spec::OWNER), (2, "iconType", ICON_TYPE)] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(id),
                    store(class, slot(l, class, m, n, name, ty)?),
                ]);
            }
        }
        "<init>" => {
            let parent = spec::parent(n);
            let id = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", d), id, class)?
                .context("Synth renderer parent")?;
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(Call(ctor));
            if n == spec::EDITOR {
                c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(n, "setBorderSelectionColor", "(Ljava/awt/Color;)V"),
                ]);
            }
        }
        "getName" => {
            let name = match n {
                spec::LIST_CELL => "List.cellRenderer",
                spec::TREE_CELL => "Tree.cellRenderer",
                _ => "Tree.cellEditor",
            };
            c.push(Call(
                l.string_literal(&name.encode_utf16().collect::<Vec<_>>()).1,
            ));
        }
        "createDefaultCellRenderer" => {
            locals.push(PAYLOAD);
            init!(spec::TREE_CELL, "()V", 1);
            c.push(LocalGet(1));
        }
        "createDefaultCellEditor" => {
            locals.extend([PAYLOAD; 3]);
            get!("tree", tree_widget::TREE_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(views::TREE, "getCellRenderer", READ_RENDERER),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(LABEL_RENDERER)?)),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                LocalSet(2),
                End,
                End,
            ]);
            init!(spec::EDITOR, ed::INIT, 3, LocalGet(1), LocalGet(2));
            c.push(LocalGet(3));
        }
        "createTreeCellEditor" => {
            locals.extend([PAYLOAD; 2]);
            init!(spec::FIELD, "()V", 1);
            init!(DEFAULT, "(Ljavax/swing/JTextField;)V", 2, LocalGet(1));
            c.extend([
                LocalGet(2),
                I32Const(1),
                call!(DEFAULT, "setClickCountToStart", "(I)V"),
                LocalGet(2),
            ]);
        }
        "getIconWidth" | "getIconHeight" | "paintIcon" => {
            c.extend([LocalGet(1), RefIsNull, If(E)]);
            get!("this$0", spec::OWNER);
            c.push(call!(
                TREE,
                "treeContext",
                "()Ljavax/swing/plaf/synth/SynthContext;"
            ));
            c.extend([LocalSet(1), End]);
            get!("iconType", ICON_TYPE);
            c.extend((1..=l.signature(d)?.params.len() as u32).map(LocalGet));
            let sig = if k == "paintIcon" {
                sy::graphics::PAINT_ICON
            } else {
                sy::graphics::ICON_SIZE
            };
            c.push(Call(l.call(class, &method(sy::GRAPHICS, k, sig), false)?));
        }
        _ => bail!("unknown Synth cell method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
