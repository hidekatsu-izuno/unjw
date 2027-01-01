use super::*;
use unjw_swing::api::{
    events::PATHS_TYPE, transfer as api, tree_selection::GET_PATHS, tree_ui::clipboard as spec,
    tree_widget::ROW, views::CONVERT,
};
const STR: &str = "java/lang/String";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    if !matches!(key, "install" | "label") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), $t == TREE_API)?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! init {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree transfer dependency")?;
        c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
    }};}
    match key {
        "<init>" => {
            let ty = l.classes.load(api::HANDLER)?;
            let ctor = l
                .construct(class, &method(api::HANDLER, "<init>", "()V"), ty, class)?
                .context("tree transfer handler")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }
        "install" => {
            locals.push(PAYLOAD);
            let shared = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: spec::HANDLER.into(),
                        name: "shared".into(),
                        descriptor: api::HANDLER_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getTransferHandler", api::GET),
                LocalTee(2),
            ]);
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            l.type_test(resource, &mut c);
            c.extend([
                LocalGet(2),
                RefIsNull,
                LocalGet(1),
                I32And,
                I32Or,
                If(EMPTY),
                LocalGet(1),
                If(EMPTY),
                GlobalGet(shared),
                RefIsNull,
                If(EMPTY),
            ]);
            init!(spec::HANDLER, "()V", 2);
            c.extend([
                LocalGet(2),
                GlobalSet(shared),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                If(BlockType::Result(PAYLOAD)),
                GlobalGet(shared),
                Else,
                RefNull(NULL_REF),
                End,
                call!(
                    COMPONENT,
                    "setTransferHandler",
                    "(Ljavax/swing/TransferHandler;)V"
                ),
                End,
            ]);
        }
        "getSourceActions" => c.push(I32Const(unjw_swing::transfer::COPY)),
        "createTransferable" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            let paths = l.classes.load(PATHS_TYPE)?;
            let chars = l.classes.load("[C")?;
            c.push(LocalGet(1));
            let tree = l.classes.load(TREE)?;
            l.type_test(tree, &mut c);
            c.extend([
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(TREE, "getSelectionPaths", GET_PATHS),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                I32Const(0),
                l.new_array(chars),
                LocalGet(2),
                cast(paths),
                RefFunc(vf!(TREE, "getRowForPath", ROW)),
                RefFunc(l.call(class, &method(spec::HANDLER, "label", spec::LABEL), false)?),
                RefFunc(vf!(STR, "toCharArray", "()[C")),
                Call(l.import(Import::SwingTreeTransfer)),
                LocalSet(3),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            init!(
                api::basic::BASIC,
                api::basic::TEXT_INIT,
                4,
                LocalGet(2),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
                LocalGet(3),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;")
            );
            c.push(LocalGet(4));
        }
        "label" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalTee(3),
                I32Const(1),
                LocalGet(0),
                LocalGet(2),
                call!(TREE, "isExpanded", "(I)Z"),
                LocalGet(0),
                call!(TREE, "getModel", GET_TREE),
                LocalGet(3),
                call!(TREE_API, "isLeaf", "(Ljava/lang/Object;)Z"),
                LocalGet(2),
                LocalGet(0),
                call!(TREE, "getLeadSelectionRow", "()I"),
                LocalGet(2),
                I32Eq,
                call!(TREE, "convertValueToText", CONVERT),
            ]);
        }
        _ => bail!("unknown tree transfer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
