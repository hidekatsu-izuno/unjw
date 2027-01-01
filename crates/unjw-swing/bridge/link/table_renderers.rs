//! Resolve per-column default renderers without retaining guest references in Rust.
use super::*;
use unjw_swing::api::{
    component::{ABSTRACT_BUTTON, CHECK, COMPONENT, LABEL},
    laf::MANAGER,
    resources::EMPTY_BORDER,
    table_renderers::{
        ACCESS, ACCESS_INIT, BOOLEAN, BORDER, CHECK_CONTEXT, DATE, DECIMAL, FORMATTER, ICON,
        NUMBER, renderer_class,
    },
    views::{GET_RENDERER, RESOURCE, TABLE},
};
use unjw_swing::table_view::renderers::Renderer;
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const MAP: &str = "java/util/Hashtable";
const MAP_TYPE: &str = "Ljava/util/Hashtable;";
const REGISTRY: &str = "defaultRenderersByColumnClass";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const COLOR: &str = "()Ljava/awt/Color;";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
const CONTEXT: &str = "Ljavax/accessibility/AccessibleContext;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let owner = m.class.as_str();
    let key = m.name.as_str();
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! static_fn {
        ($t:expr,$k:expr,$d:expr) => {
            RefFunc(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($name:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $name, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($name:expr,$d:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, owner, $name, $d)?),
            ])
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("table renderer dependency")?;
        c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
    }}}
    macro_rules! parent{($t:expr,$d:expr $(,$v:expr)*)=>{{
        let ty=l.classes.load($t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,class)?.context("table renderer base")?;
        c.extend([LocalGet(0),$($v,)*Call(ctor)]);
    }}}
    macro_rules! mirror {
        ($name:expr) => {{
            let id = l.classes.load($name)?;
            Call(l.class_mirror(id).1)
        }};
    }
    match key {
        "createDefaultRenderers" => {
            locals.push(PAYLOAD);
            init!(MAP, "()V", 1);
            put!(REGISTRY, MAP_TYPE, LocalGet(1));
            for (name, _) in Renderer::DEFAULTS {
                c.extend([
                    LocalGet(1),
                    mirror!(name),
                    mirror!(name),
                    call!(MAP, "put", PUT),
                    Drop,
                ]);
            }
        }
        "makeDefaultRenderer" => {
            locals.push(PAYLOAD);
            for (name, kind) in Renderer::DEFAULTS {
                c.extend([LocalGet(1), mirror!(name), RefEq, If(EMPTY)]);
                init!(renderer_class(kind), "()V", 2);
                c.extend([LocalGet(2), Return, End]);
            }
            c.push(RefNull(NULL_REF));
        }
        "getDefaultRenderer" => {
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "createDefaultRenderers", "()V"),
                End,
                LocalGet(0),
            ]);
            get!(REGISTRY, MAP_TYPE);
            c.extend([
                LocalGet(1),
                Call(l.class_mirror(OBJECT).1),
                RefFunc(vf!(MAP, "get", GET)),
                RefFunc(vf!(MAP, "put", PUT)),
                RefFunc(vf!(
                    "java/lang/Class",
                    "getSuperclass",
                    "()Ljava/lang/Class;"
                )),
                RefFunc(
                    l.special_call(
                        class,
                        &method(TABLE, "makeDefaultRenderer", GET_RENDERER),
                        false,
                    )?
                    .0,
                ),
                RefFunc(vf!(TABLE, key, GET_RENDERER)),
                Call(l.import(Import::SwingTableRendererLookup)),
            ]);
        }
        "<init>" if owner == ACCESS => {
            parent!(CHECK_CONTEXT, "(Ljavax/swing/JCheckBox;)V", LocalGet(1))
        }
        "<init>" => {
            let (base, kind) = match owner {
                NUMBER => (RESOURCE, Renderer::Number),
                DECIMAL => (NUMBER, Renderer::Decimal),
                DATE => (RESOURCE, Renderer::Date),
                ICON => (RESOURCE, Renderer::Icon),
                BOOLEAN => (CHECK, Renderer::Boolean),
                _ => bail!("unknown table renderer {owner}"),
            };
            parent!(base, "()V");
            if owner != DECIMAL
                && let Some(align) = kind.alignment()
            {
                c.extend([
                    LocalGet(0),
                    I32Const(align),
                    call!(
                        if owner == BOOLEAN {
                            ABSTRACT_BUTTON
                        } else {
                            LABEL
                        },
                        "setHorizontalAlignment",
                        "(I)V"
                    ),
                ]);
            }
            if owner == BOOLEAN {
                locals.push(PAYLOAD);
                init!(
                    EMPTY_BORDER,
                    "(IIII)V",
                    1,
                    I32Const(1),
                    I32Const(1),
                    I32Const(1),
                    I32Const(1)
                );
                put!("noFocusBorder", BORDER, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    I32Const(1),
                    call!(ABSTRACT_BUTTON, "setBorderPainted", "(Z)V"),
                ]);
            }
        }
        "getAccessibleContext" => {
            locals.push(PAYLOAD);
            let cache = slot(l, class, m, COMPONENT, "accessibleContext", CONTEXT)?;
            field(class, cache, 0, &mut c);
            c.extend([RefIsNull, If(EMPTY)]);
            init!(ACCESS, ACCESS_INIT, 1, LocalGet(0));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, cache),
                End,
            ]);
            field(class, cache, 0, &mut c);
        }
        "getAccessibleAction" => c.push(RefNull(NULL_REF)),
        "setValue" if owner == ICON => {
            c.extend([LocalGet(0), LocalGet(1)]);
            let icon = l.classes.load("javax/swing/Icon")?;
            l.type_test(icon, &mut c);
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Else,
                RefNull(NULL_REF),
                End,
                call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
            ]);
        }
        "setValue" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), LocalGet(1)]);
            get!("formatter", FORMATTER);
            let factory = if owner == DATE {
                static_fn!(
                    "java/text/DateFormat",
                    "getDateInstance",
                    "()Ljava/text/DateFormat;"
                )
            } else {
                static_fn!(
                    "java/text/NumberFormat",
                    "getInstance",
                    "()Ljava/text/NumberFormat;"
                )
            };
            c.extend([
                lit!(""),
                factory,
                RefFunc(vf!(
                    "java/text/Format",
                    "format",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                )),
                RefFunc(vf!(LABEL, "setText", "(Ljava/lang/String;)V")),
                Call(l.import(Import::SwingTableRendererLabel)),
                LocalSet(2),
            ]);
            put!("formatter", FORMATTER, LocalGet(2));
        }
        "getTableCellRendererComponent" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(
                    AWT,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
            ]);
            get!("noFocusBorder", BORDER);
            c.extend([
                lit!("Table.focusCellHighlightBorder"),
                RefFunc(vf!(AWT, "getForeground", COLOR)),
                RefFunc(vf!(TABLE, "getSelectionForeground", COLOR)),
                RefFunc(vf!(AWT, "getBackground", COLOR)),
                RefFunc(vf!(TABLE, "getSelectionBackground", COLOR)),
                RefFunc(vf!(AWT, "setForeground", SET_COLOR)),
                RefFunc(vf!(AWT, "setBackground", SET_COLOR)),
                RefFunc(vf!("java/lang/Boolean", "booleanValue", "()Z")),
                RefFunc(vf!(ABSTRACT_BUTTON, "setSelected", "(Z)V")),
                static_fn!(
                    MANAGER,
                    "getBorder",
                    "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                ),
                RefFunc(vf!(
                    COMPONENT,
                    "setBorder",
                    "(Ljavax/swing/border/Border;)V"
                )),
                Call(l.import(Import::SwingTableRendererCheck)),
                LocalGet(0),
            ]);
        }
        _ => bail!("unknown table renderer binding {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
