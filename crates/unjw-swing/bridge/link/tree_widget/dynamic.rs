use super::*;
use unjw_swing::api::{
    tree::{self, MUTABLE_NODE, NODE_ARG},
    tree_widget::dynamic::{ADD_CHILD, CREATE_CHILDREN, CREATE_MODEL, DYNAMIC, NODE_INIT},
    views::SET_TREE,
};
use unjw_swing::tree_view::dynamic::Source;
const VECTOR: &str = "java/util/Vector";
const ENUM: &str = "java/util/Enumeration";
const OBJECT_ARG: &str = "(Ljava/lang/Object;)V";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    macro_rules! vf {
        ($owner:expr,$key:expr,$d:expr) => {
            l.virtual_call(class, &method($owner, $key, $d), $owner == ENUM)?
                .0
        };
    }
    macro_rules! static_call {
        ($owner:expr,$key:expr,$d:expr) => {
            l.call(class, &method($owner, $key, $d), false)?
        };
    }
    macro_rules! init { ($owner:expr,$d:expr,$ix:expr $(,$arg:expr)*)=>{{
        let id=l.allocate(class,$owner)?;
        let f=l.construct(class,&method($owner,"<init>",$d),id,id)?.context("tree model constructor")?;
        c.extend([l.new_object(id),LocalTee($ix),$($arg,)*Call(f)]);
    }};}
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, DYNAMIC, $key, $d)?),
            ])
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, DYNAMIC, $key, $d)?, 0, &mut c)
        };
    }
    // Return zero for a scalar or null. The three supported containers are disjoint.
    macro_rules! kind {
        ($ix:expr) => {{
            c.push(I32Const(0));
            for (ty, source) in [
                ("[Ljava/lang/Object;", Source::Array),
                (VECTOR, Source::Vector),
                (STATE, Source::Table),
            ] {
                let id = l.classes.load(ty)?;
                c.push(LocalGet($ix));
                l.type_test(id, &mut c);
                c.extend([I32Const(source as i32), I32Mul, I32Or]);
            }
        }};
    }
    match key {
        "<init>" if m.class == TREE => {
            let ctor = l
                .construct(class, &method(TREE, "<init>", SET_TREE), class, class)?
                .context("JTree model")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(static_call!(TREE, "createTreeModel", CREATE_MODEL)),
                Call(ctor),
                LocalGet(0),
                I32Const(0),
                Call(vf!(TREE, "setRootVisible", "(Z)V")),
                LocalGet(0),
                I32Const(1),
                Call(vf!(TREE, "setShowsRootHandles", "(Z)V")),
            ]);
        }
        "createTreeModel" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let root = l
                .string_literal(&"root".encode_utf16().collect::<Vec<_>>())
                .1;
            kind!(0);
            c.push(If(EMPTY));
            init!(MUTABLE_NODE, OBJECT_ARG, 1, Call(root));
            c.extend([
                LocalGet(1),
                LocalGet(0),
                Call(static_call!(DYNAMIC, "createChildren", CREATE_CHILDREN)),
                Else,
            ]);
            init!(DYNAMIC, NODE_INIT, 1, Call(root), LocalGet(0));
            c.push(End);
            init!(
                tree::TREE,
                "(Ljavax/swing/tree/TreeNode;Z)V",
                2,
                LocalGet(1),
                I32Const(0)
            );
            c.push(LocalGet(2));
        }
        "createChildren" => {
            c.extend([LocalGet(0), LocalGet(1)]);
            kind!(1);
            c.extend([
                RefFunc(vf!(VECTOR, "size", "()I")),
                RefFunc(vf!(VECTOR, "elementAt", "(I)Ljava/lang/Object;")),
                RefFunc(vf!(STATE, "keys", "()Ljava/util/Enumeration;")),
                RefFunc(vf!(ENUM, "hasMoreElements", "()Z")),
                RefFunc(vf!(ENUM, "nextElement", OBJ)),
                RefFunc(vf!(STATE, "get", GET)),
                RefFunc(static_call!(DYNAMIC, "addChild", ADD_CHILD)),
                Call(l.import(Import::SwingTreeChildren)),
            ]);
        }
        "addChild" => {
            locals.push(PAYLOAD);
            init!(DYNAMIC, NODE_INIT, 3, LocalGet(1), LocalGet(2));
            c.extend([
                LocalGet(0),
                LocalGet(3),
                Call(vf!(MUTABLE_NODE, "add", NODE_ARG)),
            ]);
        }
        "<init>" => {
            let parent = l.classes.load(MUTABLE_NODE)?;
            let ctor = l
                .construct(
                    class,
                    &method(MUTABLE_NODE, "<init>", OBJECT_ARG),
                    parent,
                    class,
                )?
                .context("dynamic node parent")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
            put!("loadedChildren", "Z", I32Const(0));
            put!("childValue", "Ljava/lang/Object;", LocalGet(2));
            c.push(LocalGet(0));
            kind!(2);
            c.extend([
                I32Eqz,
                I32Eqz,
                Call(vf!(MUTABLE_NODE, "setAllowsChildren", "(Z)V")),
            ]);
        }
        "loadChildren" => {
            put!("loadedChildren", "Z", I32Const(1));
            c.push(LocalGet(0));
            get!("childValue", "Ljava/lang/Object;");
            c.push(Call(static_call!(
                DYNAMIC,
                "createChildren",
                CREATE_CHILDREN
            )));
        }
        "isLeaf" => c.extend([
            LocalGet(0),
            Call(vf!(MUTABLE_NODE, "getAllowsChildren", "()Z")),
            I32Eqz,
        ]),
        "getChildCount" | "getChildAt" | "children" => {
            get!("loadedChildren", "Z");
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                Call(vf!(DYNAMIC, "loadChildren", "()V")),
                End,
                LocalGet(0),
            ]);
            if key == "getChildAt" {
                c.push(LocalGet(1));
            }
            c.push(Call(
                l.special_call(class, &method(MUTABLE_NODE, key, d), false)?
                    .0,
            ));
        }
        _ => bail!("unknown dynamic tree method {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
