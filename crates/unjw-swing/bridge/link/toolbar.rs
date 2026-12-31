//! Guest references for JToolBar, including user-supplied layouts and Actions.
use super::*;
use unjw_swing::api::{
    ACTION_API,
    component::{ABSTRACT_BUTTON, COMPONENT, PUSH, SEPARATOR, SET_ACTION},
    laf,
    size::BOX_LAYOUT,
    toolbar::*,
};
use unjw_swing::controls::toolbar::ROLLOVER;
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const DIMENSION: &str = "java/awt/Dimension";
const GET_LAYOUT: &str = "()Ljava/awt/LayoutManager;";
const PCL: &str = "(Ljava/beans/PropertyChangeListener;)V";
const BOOL: &str = "java/lang/Boolean";
const STR: &str = "()Ljava/lang/String;";
const GET_PROPERTY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let owner = m.class.as_str();
    let args = l.signature(d)?.params.len() as u32;
    let n = args + 1;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), $t == ACTION_API)?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! base {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,owner,$key,$ty)?)])}}
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("toolbar dependency")?;
 c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
 }};}
    macro_rules! parent{($t:expr,$d:expr $(,$v:expr)*)=>{{
 let ty=l.classes.load($t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,class)?.context("toolbar superclass")?;
 c.extend([LocalGet(0),$($v,)*Call(ctor)]);
 }};}
    macro_rules! install_layout {
        ($i:expr) => {{
            init!(
                LAYOUT,
                TOOL_LAYOUT,
                $i,
                LocalGet(0),
                LocalGet(0),
                call!(BAR, "getOrientation", "()I")
            );
            c.extend([
                LocalGet(0),
                LocalGet($i),
                call!(BAR, "setLayout", SET_LAYOUT),
            ]);
        }};
    }
    macro_rules! children {
        ($op:expr,$idx:expr,$child:expr) => {{
            c.extend([
                LocalGet(0),
                call!(CONT, "getComponents", "()[Ljava/awt/Component;"),
                cast(l.classes.load("[Ljava/awt/Component;")?),
                I32Const($op),
                $idx,
                $child,
            ]);
            for key in ["width", "height"] {
                c.push(I32Const(read_slot(l, class, m, DIMENSION, key, "I")? as i32));
            }
            c.extend([
                RefFunc(l.call(
                    class,
                    &method(BAR, "isToolBarSeparator", "(Ljava/awt/Component;)Z"),
                    false,
                )?),
                RefFunc(vf!(SEPARATOR, "setOrientation", "(I)V")),
                RefFunc(vf!(SEP, "getSeparatorSize", SIZE)),
                RefFunc(vf!(SEP, "setSeparatorSize", SET_SIZE)),
                RefFunc(l.call(
                    class,
                    &method(BAR, "newSize", "(II)Ljava/awt/Dimension;"),
                    false,
                )?),
                Call(l.import(Import::SwingToolBarChildren)),
            ]);
        }};
    }
    if !matches!(k, "isToolBarSeparator" | "newSize") {
        nonnull(0, l, &mut c);
    }
    if owner == LAYOUT {
        const LM: &str = "Ljavax/swing/BoxLayout;";
        match k {
            "<init>" => {
                locals.push(PAYLOAD);
                init!(
                    BOX_LAYOUT,
                    "(Ljava/awt/Container;I)V",
                    3,
                    LocalGet(1),
                    LocalGet(2),
                    I32Const(0),
                    Call(l.import(Import::SwingToolBarAxis))
                );
                put!("lm", LM, LocalGet(3));
            }
            "propertyChange" => {
                let ev = "java/beans/PropertyChangeEvent";
                locals.push(PAYLOAD);
                c.extend([
                    lit!("orientation"),
                    LocalGet(1),
                    call!(ev, "getPropertyName", STR),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                init!(
                    BOX_LAYOUT,
                    "(Ljava/awt/Container;I)V",
                    2,
                    LocalGet(1),
                    call!(ev, "getSource", "()Ljava/lang/Object;"),
                    LocalGet(1),
                    call!(ev, "getNewValue", "()Ljava/lang/Object;"),
                    call!("java/lang/Integer", "intValue", "()I"),
                    I32Const(0),
                    Call(l.import(Import::SwingToolBarAxis))
                );
                put!("lm", LM, LocalGet(2));
                c.push(End);
            }
            _ => {
                get!("lm", LM);
                for arg in 1..=args {
                    c.push(LocalGet(arg));
                }
                c.push(call!(BOX_LAYOUT, k, d));
            }
        }
    } else if owner == SEP {
        match k {
            "<init>" => {
                parent!(SEPARATOR, "(I)V", I32Const(0));
                c.extend([
                    LocalGet(0),
                    if args == 0 {
                        RefNull(NULL_REF)
                    } else {
                        LocalGet(1)
                    },
                    call!(SEP, "setSeparatorSize", SET_SIZE),
                ]);
            }
            "getUIClassID" => c.push(lit!("ToolBarSeparatorUI")),
            "getSeparatorSize" => get!("separatorSize", DIM),
            "setSeparatorSize" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    base!(SEPARATOR, "updateUI", "()V"),
                ]);
                get!("separatorSize", DIM);
                c.extend([RefIsNull, If(EMPTY)]);
                init!(DIMENSION, "(II)V", 2, I32Const(10), I32Const(10));
                put!("separatorSize", DIM, LocalGet(2));
                c.extend([End, Else]);
                put!("separatorSize", DIM, LocalGet(1));
                c.extend([End, LocalGet(0), call!(AWT, "invalidate", "()V")]);
            }
            _ => {
                locals.push(PAYLOAD);
                get!("separatorSize", DIM);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    base!(SEPARATOR, k, d),
                    Else,
                    LocalGet(1),
                    call!(DIMENSION, "getSize", SIZE),
                    End,
                ]);
            }
        }
    } else {
        match k {
            "isToolBarSeparator" => c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SEP)?)),
            ]),
            "newSize" => {
                locals.push(PAYLOAD);
                init!(DIMENSION, "(II)V", 2, LocalGet(0), LocalGet(1));
                c.push(LocalGet(2));
            }
            "<init>" => {
                parent!(COMPONENT, "()V");
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    if d.contains("String") {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    },
                    call!(AWT, "setName", "(Ljava/lang/String;)V"),
                ]);
                if d.ends_with("I)V") {
                    if args == 2 {
                        c.extend([
                            I32Const(0),
                            LocalGet(2),
                            Call(l.import(Import::SwingPlacement)),
                            I32Eqz,
                            If(EMPTY),
                        ]);
                        c.extend(exceptions::throw_new(
                            l.exception(Builtin::IllegalArgumentException),
                        ));
                        c.push(End);
                        put!("orientation", "I", LocalGet(2));
                    } else {
                        super::component::validate_placement(l, 0, &mut c);
                        put!("orientation", "I", LocalGet(1));
                    }
                }
                put!("paintBorder", "Z", I32Const(1));
                put!("floatable", "Z", I32Const(1));
                install_layout!(n);
                c.extend([LocalGet(0), call!(BAR, "updateUI", "()V")]);
            }
            "getUIClassID" => c.push(lit!("ToolBarUI")),
            "getUI" if d == READ_UI => field(
                class,
                read_slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            ),
            "getUI" => c.extend([LocalGet(0), call!(BAR, k, READ_UI)]),
            "updateUI" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    Call(l.call(class, &method(laf::MANAGER, "getUI", laf::GET_UI), false)?),
                    call!(BAR, "setUI", WRITE_UI),
                    LocalGet(0),
                    call!(CONT, "getLayout", GET_LAYOUT),
                    RefIsNull,
                    If(EMPTY),
                ]);
                install_layout!(1);
                c.extend([End, LocalGet(0), call!(AWT, "invalidate", "()V")]);
            }
            "setUI" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(CONT, "getLayout", GET_LAYOUT),
                    LocalSet(2),
                    LocalGet(0),
                    LocalGet(1),
                    base!(COMPONENT, k, "(Ljavax/swing/plaf/ComponentUI;)V"),
                    LocalGet(1),
                    RefIsNull,
                    LocalGet(2),
                    RefIsNull,
                    I32Or,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    call!(CONT, "getLayout", GET_LAYOUT),
                    RefIsNull,
                    If(EMPTY),
                ]);
                install_layout!(2);
                c.extend([End, End]);
            }
            "setLayout" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(CONT, "getLayout", GET_LAYOUT),
                    LocalTee(2),
                ]);
                let pcl = l.classes.load("java/beans/PropertyChangeListener")?;
                l.type_test(pcl, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    call!(COMPONENT, "removePropertyChangeListener", PCL),
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    base!(CONT, k, d),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(LAYOUT)?)),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    call!(COMPONENT, "addPropertyChangeListener", PCL),
                    End,
                ]);
            }
            "getComponentIndex" => {
                locals.push(ValType::I32);
                children!(0, I32Const(0), LocalGet(1));
                c.extend([LocalSet(2), Drop, LocalGet(2)]);
            }
            "getComponentAtIndex" => {
                children!(1, LocalGet(1), RefNull(NULL_REF));
                c.push(Drop);
            }
            "getMargin" => {
                locals.push(PAYLOAD);
                get!("margin", MARGIN);
                c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
                init!(
                    "java/awt/Insets",
                    "(IIII)V",
                    1,
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0)
                );
                c.extend([End, LocalGet(1)]);
            }
            "setMargin" => {
                locals.push(PAYLOAD);
                get!("margin", MARGIN);
                c.push(LocalSet(2));
                put!("margin", MARGIN, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!("margin"),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    LocalGet(0),
                    call!(COMPONENT, "revalidate", "()V"),
                    LocalGet(0),
                    call!(COMPONENT, "repaint", "()V"),
                ]);
            }
            "getOrientation" => get!("orientation", "I"),
            "isBorderPainted" => get!("paintBorder", "Z"),
            "isFloatable" => get!("floatable", "Z"),
            "setOrientation" | "setFloatable" | "setBorderPainted" => {
                let (key, prop, ty, notify) = match k {
                    "setOrientation" => {
                        ("orientation", "orientation", "I", "(Ljava/lang/String;II)V")
                    }
                    "setFloatable" => ("floatable", "floatable", "Z", "(Ljava/lang/String;ZZ)V"),
                    _ => (
                        "paintBorder",
                        "borderPainted",
                        "Z",
                        "(Ljava/lang/String;ZZ)V",
                    ),
                };
                if k == "setOrientation" {
                    super::component::validate_placement(l, 0, &mut c);
                }
                locals.push(ValType::I32);
                get!(key, ty);
                c.extend([LocalTee(2), LocalGet(1), I32Ne, If(EMPTY)]);
                put!(key, ty, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!(prop),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", notify),
                ]);
                if k == "setOrientation" {
                    c.extend([
                        LocalGet(0),
                        call!(BAR, "getUI", READ_UI),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(BASIC)?)),
                        If(EMPTY),
                    ]);
                    children!(2, LocalGet(1), RefNull(NULL_REF));
                    c.extend([Drop, Drop, End]);
                }
                c.extend([
                    LocalGet(0),
                    call!(COMPONENT, "revalidate", "()V"),
                    LocalGet(0),
                    call!(COMPONENT, "repaint", "()V"),
                    End,
                ]);
            }
            "paintBorder" => c.extend([
                LocalGet(0),
                call!(BAR, "isBorderPainted", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                base!(COMPONENT, k, d),
                End,
            ]),
            "setRollover" => c.extend([
                LocalGet(0),
                lit!(ROLLOVER),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]),
            "isRollover" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    lit!(ROLLOVER),
                    call!(COMPONENT, "getClientProperty", GET_PROPERTY),
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                    LocalGet(1),
                    call!(BOOL, "booleanValue", "()Z"),
                    End,
                ]);
            }
            "addSeparator" if args == 0 => {
                c.extend([LocalGet(0), RefNull(NULL_REF), call!(BAR, k, SET_SIZE)])
            }
            "addSeparator" => {
                locals.push(PAYLOAD);
                init!(SEP, SET_SIZE, 2, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                    Drop,
                ]);
            }
            "addImpl" => {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(SEP)?)),
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(BAR, "getOrientation", "()I"),
                    I32Const(1),
                    Call(l.import(Import::SwingToolBarAxis)),
                    call!(SEPARATOR, "setOrientation", "(I)V"),
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    base!(CONT, k, d),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(PUSH)?)),
                    If(EMPTY),
                    LocalGet(1),
                    I32Const(0),
                    call!(PUSH, "setDefaultCapable", "(Z)V"),
                    End,
                ]);
            }
            "add" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BAR, "createActionComponent", ACTION_BUTTON),
                    LocalTee(2),
                    LocalGet(1),
                    call!(ABSTRACT_BUTTON, "setAction", SET_ACTION),
                    LocalGet(0),
                    LocalGet(2),
                    call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                    Drop,
                    LocalGet(2),
                ]);
            }
            "createActionComponent" => {
                locals.push(PAYLOAD);
                init!(PUSH, "()V", 2);
                c.extend([
                    LocalGet(1),
                    lit!(unjw_swing::action::SMALL_ICON),
                    lit!(unjw_swing::action::LARGE_ICON_KEY),
                    RefFunc(vf!(
                        ACTION_API,
                        "getValue",
                        "(Ljava/lang/String;)Ljava/lang/Object;"
                    )),
                    Call(l.import(Import::SwingToolBarIcon)),
                    If(EMPTY),
                    LocalGet(2),
                    I32Const(1),
                    call!(ABSTRACT_BUTTON, "setHideActionText", "(Z)V"),
                    End,
                    LocalGet(2),
                    I32Const(0),
                    call!(ABSTRACT_BUTTON, "setHorizontalTextPosition", "(I)V"),
                    LocalGet(2),
                    I32Const(3),
                    call!(ABSTRACT_BUTTON, "setVerticalTextPosition", "(I)V"),
                    LocalGet(2),
                ]);
            }
            "createActionChangeListener" => c.push(RefNull(NULL_REF)),
            _ => bail!("unsupported toolbar method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
