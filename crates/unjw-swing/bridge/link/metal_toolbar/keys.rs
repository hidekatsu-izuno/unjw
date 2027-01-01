use super::*;
use unjw_swing::api::{
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
    toolbar::READ_UI,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(
                class,
                read_slot(l, class, m, &m.class, $key, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! new{($t:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
 let id=l.allocate(class,$t)?;let init=l.construct(class,&method($t,"<init>",$d),id,id)?.context("toolbar navigation")?;
 c.extend([l.new_object(id),LocalTee($i),$($v,)* Call(init)]);
 }}}
    match m.name.as_str() {
        "<init>" => {
            let base = l.classes.load(ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                    base,
                    class,
                )?
                .context("toolbar action")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, tb::ACTION, "direction", "I")?),
            ]);
        }
        "actionPerformed" => {
            c.extend([
                LocalGet(1),
                call!(
                    "java/awt/event/ActionEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                call!(BAR, "getUI", READ_UI),
            ]);
            get!("direction", "I");
            c.push(call!(BASIC, "navigateFocusedComp", "(I)V"));
        }
        "installKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("toolBar", tb::BAR);
            c.push(LocalSet(1));
            new!("javax/swing/plaf/ActionMapUIResource", 2, "()V");
            new!("javax/swing/plaf/InputMapUIResource", 3, "()V");
            for (name, dir, arrow, pad) in [
                ("navigateUp", 1, 38, 224),
                ("navigateDown", 5, 40, 225),
                ("navigateRight", 3, 39, 227),
                ("navigateLeft", 7, 37, 226),
            ] {
                new!(
                    tb::ACTION,
                    4,
                    "(Ljava/lang/String;I)V",
                    lit!(name),
                    I32Const(dir)
                );
                c.extend([
                    LocalGet(2),
                    lit!(name),
                    LocalGet(4),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
                for code in [arrow, pad] {
                    c.extend([
                        LocalGet(3),
                        I32Const(code),
                        I32Const(0),
                        I32Const(0),
                        stat!(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                        lit!(name),
                        call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                    ]);
                }
            }
            c.extend([
                lit!("ToolBar.ancestorInputMap"),
                stat!(MANAGER, "get", GET),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalSet(3),
                End,
                LocalGet(1),
                I32Const(1),
                LocalGet(3),
                utility!(2),
                LocalGet(1),
                LocalGet(2),
                utility!(3),
            ]);
        }
        "uninstallKeyboardActions" => {
            get!("toolBar", tb::BAR);
            c.extend([RefNull(NULL_REF), utility!(3)]);
            get!("toolBar", tb::BAR);
            c.extend([I32Const(1), RefNull(NULL_REF), utility!(2)]);
        }
        "navigateFocusedComp" => {
            locals.extend([PAYLOAD, I, I, I, I, PAYLOAD]);
            get!("toolBar", tb::BAR);
            c.extend([
                LocalTee(2),
                call!(CT, "getComponentCount", "()I"),
                LocalSet(3),
            ]);
            get!("focusedCompIndex", "I");
            c.extend([
                LocalTee(4),
                LocalGet(3),
                I32GeU,
                If(E),
                Return,
                End,
                LocalGet(1),
                I32Const(3),
                I32Eq,
                LocalGet(1),
                I32Const(5),
                I32Eq,
                I32Or,
                If(E),
                I32Const(1),
                LocalSet(5),
                Else,
                LocalGet(1),
                I32Const(1),
                I32Ne,
                LocalGet(1),
                I32Const(7),
                I32Ne,
                I32And,
                If(E),
                Return,
                End,
                I32Const(-1),
                LocalSet(5),
                End,
                Block(E),
                Loop(E),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalTee(6),
                LocalGet(3),
                I32GeU,
                BrIf(1),
                LocalGet(2),
                LocalGet(4),
                LocalGet(5),
                I32Add,
                LocalGet(3),
                I32Add,
                LocalGet(3),
                I32RemU,
                LocalTee(4),
                call!(BAR, "getComponentAtIndex", "(I)Ljava/awt/Component;"),
                LocalTee(7),
                RefIsNull,
                BrIf(0),
                LocalGet(7),
                call!(AWT, "isFocusTraversable", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(7),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(7),
                call!(AWT, "requestFocus", "()V"),
                End,
                End,
            ]);
        }
        _ => bail!("unknown toolbar key method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
