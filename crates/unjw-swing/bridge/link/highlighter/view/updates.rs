use super::*;
use unjw_swing::api::text::{DOC_EVENT, ELEMENT_ARRAY, ELEMENT_CHANGE, EVENT_KIND, KIND_DESC};
const CHILDREN: &str = "()[Ljavax/swing/text/Element;";
const TYPE: &str = "()Ljavax/swing/event/DocumentEvent$EventType;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$key:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $key, $d),
                matches!($t, DOC_EVENT | ELEMENT_CHANGE | spec::FACTORY),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(vf!($t, $key, $d))
        };
    }
    macro_rules! view {
        ($key:expr,$d:expr) => {
            call!(VIEW, $key, $d)
        };
    }
    macro_rules! get {
        ($key:expr) => {
            field(class, read_slot(l, class, m, VIEW, $key, "I")?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, VIEW, $key, "I")?),
            ])
        };
    }
    macro_rules! constant {
        ($owner:expr,$key:expr,$d:expr) => {{
            let ty = l.classes.load($owner)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $owner.into(),
                        name: $key.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(index)]);
        }};
    }
    macro_rules! change {
        () => {
            c.extend([
                LocalGet(1),
                LocalGet(0),
                view!("getElement", spec::GET_ELEMENT),
                call!(
                    DOC_EVENT,
                    "getChange",
                    "(Ljavax/swing/text/Element;)Ljavax/swing/event/DocumentEvent$ElementChange;"
                ),
                LocalSet(4),
            ])
        };
    }
    match k {
        "insertUpdate" | "removeUpdate" | "changedUpdate" => {
            locals.push(PAYLOAD);
            if k == "insertUpdate" {
                change!();
            }
            c.extend([
                LocalGet(0),
                view!("getViewCount", "()I"),
                I32Const(0),
                I32LeS,
                If(EMPTY),
                Return,
                End,
            ]);
            if k != "insertUpdate" {
                change!();
            }
            c.extend([
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(4),
                LocalGet(1),
                LocalGet(3),
                view!("updateChildren", spec::UPDATE_CHILDREN),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                LocalSet(4),
                End,
                End,
                LocalGet(0),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                view!("forwardUpdate", spec::FORWARD),
                LocalGet(0),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                view!("updateLayout", spec::UPDATE_LAYOUT),
            ]);
        }
        "updateChildren" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            let elements = l.classes.load(ELEMENT_ARRAY)?;
            let views = l.classes.load(spec::VIEWS)?;
            c.extend([
                LocalGet(1),
                call!(ELEMENT_CHANGE, "getChildrenRemoved", CHILDREN),
                LocalSet(4),
                LocalGet(1),
                call!(ELEMENT_CHANGE, "getChildrenAdded", CHILDREN),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                cast(elements),
                ArrayLen,
                LocalTee(7),
                l.new_array(views),
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(8),
                LocalGet(7),
                I32GeS,
                BrIf(1),
                LocalGet(6),
                cast(views),
                LocalGet(8),
                LocalGet(3),
                LocalGet(5),
                cast(elements),
                LocalGet(8),
                ArrayGet(elements),
                call!(
                    spec::FACTORY,
                    "create",
                    "(Ljavax/swing/text/Element;)Ljavax/swing/text/View;"
                ),
                ArraySet(views),
                LocalGet(8),
                I32Const(1),
                I32Add,
                LocalSet(8),
                Br(0),
                End,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(ELEMENT_CHANGE, "getIndex", "()I"),
                LocalGet(4),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(4),
                cast(elements),
                ArrayLen,
                End,
                LocalGet(6),
                view!("replace", spec::REPLACE),
                I32Const(1),
            ]);
        }
        "calculateUpdateIndexes" => {
            locals.extend([I, I, I, I, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(DOC_EVENT, "getOffset", "()I"),
                LocalSet(2),
                LocalGet(0),
                LocalGet(2),
            ]);
            constant!(BIAS, "Forward", POS_BIAS);
            c.extend([
                view!("getViewIndex", spec::INDEX),
                LocalSet(3),
                LocalGet(1),
                call!(DOC_EVENT, "getType", TYPE),
            ]);
            constant!(EVENT_KIND, "REMOVE", KIND_DESC);
            c.extend([
                RefEq,
                LocalTee(5),
                LocalGet(3),
                I32Const(-1),
                I32Eq,
                I32And,
                If(EMPTY),
                LocalGet(2),
                LocalGet(0),
                view!("getEndOffset", "()I"),
                I32GeS,
                If(EMPTY),
                LocalGet(0),
                view!("getViewCount", "()I"),
                I32Const(1),
                I32Sub,
                LocalSet(3),
                End,
                End,
                LocalGet(3),
                LocalSet(4),
                LocalGet(3),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                view!("getView", spec::CHILD),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(6),
                view!("getStartOffset", "()I"),
                LocalGet(2),
                I32Eq,
                LocalGet(2),
                I32Const(0),
                I32GtS,
                I32And,
                If(EMPTY),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalSet(3),
                End,
                End,
                End,
                LocalGet(5),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                call!(DOC_EVENT, "getLength", "()I"),
                I32Add,
            ]);
            constant!(BIAS, "Forward", POS_BIAS);
            c.extend([
                view!("getViewIndex", spec::INDEX),
                LocalTee(4),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                LocalGet(0),
                view!("getViewCount", "()I"),
                I32Const(1),
                I32Sub,
                LocalSet(4),
                End,
                End,
                LocalGet(3),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(0),
                LocalSet(3),
                End,
            ]);
            put!("firstUpdateIndex", 3);
            put!("lastUpdateIndex", 4);
        }
        "forwardUpdate" => {
            locals.extend([PAYLOAD, I, I]);
            let elems = l.classes.load(ELEMENT_ARRAY)?;
            c.extend([
                LocalGet(0),
                LocalGet(2),
                view!("calculateUpdateIndexes", spec::CALCULATE),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(ELEMENT_CHANGE, "getChildrenAdded", CHILDREN),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                cast(elems),
                ArrayLen,
                LocalTee(7),
                If(EMPTY),
                LocalGet(1),
                call!(ELEMENT_CHANGE, "getIndex", "()I"),
                LocalSet(6),
                End,
                End,
                End,
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
            ]);
            get!("firstUpdateIndex");
            get!("lastUpdateIndex");
            c.extend([
                LocalGet(6),
                LocalGet(7),
                RefFunc(vf!(VIEW, "getView", spec::CHILD)),
                RefFunc(vf!(VIEW, "getChildAllocation", spec::ALLOC)),
                RefFunc(vf!(VIEW, "forwardUpdateToView", spec::FORWARD_CHILD)),
                Call(l.import(Import::SwingTextViewForward)),
            ]);
        }
        "forwardUpdateToView" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(2), call!(DOC_EVENT, "getType", TYPE), LocalSet(5)]);
            for (ty, op) in [
                ("INSERT", "insertUpdate"),
                ("REMOVE", "removeUpdate"),
                ("CHANGE", "changedUpdate"),
            ] {
                if ty != "CHANGE" {
                    c.push(LocalGet(5));
                    constant!(EVENT_KIND, ty, KIND_DESC);
                    c.extend([RefEq, If(EMPTY)]);
                }
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    view!(op, spec::UPDATE),
                ]);
                if ty != "CHANGE" {
                    c.extend([Return, End]);
                }
            }
        }
        "updateLayout" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(3),
                RefIsNull,
                I32Or,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                view!("preferenceChanged", spec::CHANGED),
                LocalGet(0),
                view!("getContainer", spec::HOST),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                call!(AWT, "repaint", "()V"),
                End,
            ]);
        }
        "updateAfterChange" => {}
        _ => bail!("unknown View update {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
