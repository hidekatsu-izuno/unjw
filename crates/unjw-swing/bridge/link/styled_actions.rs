//! StyledEditorKit commands share the defaults and override insert-break.
//! Mutations go through StyledDocument and the installed kit's input set.
use super::*;
use unjw_swing::api::{
    attributes::{ALL, MUT, SIMPLE, STYLE},
    editor_kit::{ACTIONS, DEFAULT, GET_KIT, INPUT, PANE, STYLED, pane::DOC_API},
    styled::SET_ATTR,
    styled_actions::{
        ALIGN, APPLY, BASE, BOLD, BREAK, COLOR, DOC, FAMILY, GET_EDITOR, GET_STYLE_KIT,
        INIT_FAMILY, INIT_NUMBER, ITALIC, SIZE, TOGGLES, UNDERLINE, setting,
    },
    text::{GET_DOC, TEXT_COMPONENT as TEXT},
    text_actions::{ARRAY, AUGMENT, INIT, TARGET, TEXT_ACTION},
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const EVT: &str = "java/awt/event/ActionEvent";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn actions<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    _m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    c.extend([
        LocalGet(0),
        Call(
            l.special_call(class, &method(DEFAULT, "getActions", ACTIONS), false)?
                .0,
        ),
        Call(l.call(class, &method(BASE, "styledActions", ACTIONS), false)?),
        Call(l.call(class, &method(TEXT_ACTION, "augmentList", AUGMENT), false)?),
        End,
    ]);
    Ok(Body::new(vec![], c))
}
fn commands<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let arr = l.classes.load(ARRAY)?;
    let cache = l
        .field(
            class,
            m,
            &FieldRef {
                class: BASE.into(),
                name: "commands".into(),
                descriptor: ARRAY.into(),
            },
            true,
            true,
        )?
        .index;
    let mut c = vec![
        GlobalGet(cache),
        RefIsNull,
        If(E),
        I32Const(19),
        l.new_array(arr),
        LocalSet(0),
    ];
    let mut index = 0;
    macro_rules! push{($ty:expr,$d:expr $(,$arg:expr)*)=>{{
 let id=l.allocate(class,$ty)?;
 let init=l.construct(class,&method($ty,"<init>",$d),id,id)?.context("styled editor command")?;
 c.extend([l.new_object(id),LocalTee(1),$($arg,)*Call(init),LocalGet(0),cast(arr),I32Const(index),LocalGet(1),ArraySet(arr)]);index+=1;
 }};}
    for family in ["SansSerif", "Monospaced", "Serif"] {
        push!(
            FAMILY,
            INIT_FAMILY,
            lit(l, &format!("font-family-{family}")),
            lit(l, family)
        );
    }
    for size in [8, 10, 12, 14, 16, 18, 24, 36, 48] {
        push!(
            SIZE,
            INIT_NUMBER,
            lit(l, &format!("font-size-{size}")),
            I32Const(size)
        );
    }
    for (n, name) in ["left-justify", "center-justify", "right-justify"]
        .into_iter()
        .enumerate()
    {
        push!(ALIGN, INIT_NUMBER, lit(l, name), I32Const(n as i32));
    }
    for (ty, _) in TOGGLES {
        push!(ty, "()V");
    }
    debug_assert_eq!(index, 19);
    c.extend([LocalGet(0), GlobalSet(cache), End, GlobalGet(cache), End]);
    Ok(Body::new(vec![PAYLOAD, PAYLOAD], c))
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    if key == "styledActions" {
        return commands(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), matches!($o, MUT | DOC_API))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! input {
        ($editor:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet($editor),
                call!(BASE, "getStyledEditorKit", GET_STYLE_KIT),
                call!(STYLED, "getInputAttributes", INPUT),
            ])
        };
    }
    macro_rules! attrs {
        ($i:expr) => {{
            let id = l.allocate(class, SIMPLE)?;
            let init = l
                .construct(class, &method(SIMPLE, "<init>", "()V"), id, id)?
                .context("text attributes")?;
            c.extend([l.new_object(id), LocalTee($i), Call(init)]);
        }};
    }
    match key {
        "<init>" => {
            let parent = if name == BASE { TEXT_ACTION } else { BASE };
            let id = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, key, INIT), id, class)?
                .context("styled action super")?;
            let label = TOGGLES
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, label)| lit(l, label))
                .unwrap_or(LocalGet(1));
            c.extend([LocalGet(0), label, Call(init)]);
            if let Some((k, d, _)) = setting(name) {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(class, slot(l, class, m, name, k, d)?),
                ]);
            }
        }
        "getEditor" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(TEXT_ACTION, "getTextComponent", TARGET),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                If(E),
                LocalGet(2),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "getStyledDocument" | "getStyledEditorKit" => {
            locals.push(PAYLOAD);
            let (ty, k, d, message) = if key == "getStyledDocument" {
                (
                    DOC_API,
                    "getDocument",
                    GET_DOC,
                    "document must be StyledDocument",
                )
            } else {
                (
                    STYLED,
                    "getEditorKit",
                    GET_KIT,
                    "EditorKit must be StyledEditorKit",
                )
            };
            c.extend([LocalGet(1), call!(PANE, k, d), LocalTee(2)]);
            let id = l.classes.load(ty)?;
            l.type_test(id, &mut c);
            c.extend([I32Eqz, If(E)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit(l, message),
                &mut c,
            );
            c.extend([End, LocalGet(2)]);
        }
        "setCharacterAttributes" | "setParagraphAttributes" => {
            let character = key == "setCharacterAttributes";
            locals.extend([I, I, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(TEXT, "getSelectionStart", "()I"),
                LocalSet(4),
                LocalGet(1),
                call!(TEXT, "getSelectionEnd", "()I"),
                LocalGet(4),
                I32Sub,
                LocalSet(5),
            ]);
            if character {
                c.extend([LocalGet(5), If(E)]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASE, "getStyledDocument", DOC),
                LocalGet(4),
                LocalGet(5),
                LocalGet(2),
                LocalGet(3),
                call!(DOC_API, key, SET_ATTR),
            ]);
            if character {
                c.push(End);
                input!(1);
                c.extend([
                    LocalSet(6),
                    LocalGet(3),
                    If(E),
                    LocalGet(6),
                    LocalGet(6),
                    call!(MUT, "removeAttributes", ALL),
                    End,
                    LocalGet(6),
                    LocalGet(2),
                    call!(MUT, "addAttributes", ALL),
                ]);
            }
        }
        "actionPerformed" if name == BREAK => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(TEXT_ACTION, "getTextComponent", TARGET),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(TEXT, "isEnabled", "()Z"),
                LocalGet(2),
                call!(TEXT, "isEditable", "()Z"),
                I32And,
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                If(E),
            ]);
            attrs!(3);
            c.push(LocalGet(3));
            input!(2);
            c.extend([
                call!(MUT, "addAttributes", ALL),
                End,
                LocalGet(2),
                lit(l, "\n"),
                call!(TEXT, "replaceSelection", INIT),
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            input!(2);
            c.extend([
                LocalTee(4),
                LocalGet(4),
                call!(MUT, "removeAttributes", ALL),
                LocalGet(4),
                LocalGet(3),
                call!(MUT, "addAttributes", ALL),
                End,
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASE, "getEditor", GET_EDITOR),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            attrs!(3);
            if let Some((k, d, _)) = setting(name) {
                let numeric = d == "I";
                locals.extend([if numeric { I } else { PAYLOAD }, PAYLOAD, PAYLOAD]);
                field(class, read_slot(l, class, m, name, k, d)?, 0, &mut c);
                c.extend([
                    LocalSet(4),
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    call!(EVT, "getSource", "()Ljava/lang/Object;"),
                    LocalGet(2),
                    RefEq,
                    If(E),
                    LocalGet(1),
                    call!(EVT, "getActionCommand", "()Ljava/lang/String;"),
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                if name == FAMILY {
                    c.extend([LocalGet(5), LocalSet(4)]);
                } else {
                    // Invalid number commands fall back to the constructor argument.
                    c.extend([
                        Block(E),
                        Block(BlockType::Result(PAYLOAD)),
                        TryTable(
                            E,
                            std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                                tag: exceptions::TAG,
                                label: 0,
                            }]),
                        ),
                        LocalGet(5),
                    ]);
                    if numeric {
                        c.extend([
                            I32Const(10),
                            stat!("java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I"),
                        ]);
                    } else {
                        c.push(stat!(
                            "java/awt/Color",
                            "decode",
                            "(Ljava/lang/String;)Ljava/awt/Color;"
                        ));
                    }
                    c.extend([
                        LocalSet(4),
                        End,
                        Br(1),
                        End,
                        LocalTee(6),
                        RefTestNonNull(HeapType::Concrete(
                            l.classes.load("java/lang/NumberFormatException")?,
                        )),
                        I32Eqz,
                        If(E),
                        LocalGet(6),
                        Throw(exceptions::TAG),
                        End,
                        End,
                    ]);
                }
                c.extend([End, End, End]);
                if name != ALIGN {
                    c.extend([
                        LocalGet(4),
                        if numeric { I32Eqz } else { RefIsNull },
                        If(E),
                        Return,
                        End,
                    ]);
                }
                let setter = match name {
                    FAMILY => "setFontFamily",
                    SIZE => "setFontSize",
                    ALIGN => "setAlignment",
                    COLOR => "setForeground",
                    _ => unreachable!(),
                };
                c.extend([
                    LocalGet(3),
                    LocalGet(4),
                    stat!(STYLE, setter, &format!("(L{MUT};{d})V")),
                ]);
            } else {
                let kind = match name {
                    BOLD => "Bold",
                    ITALIC => "Italic",
                    UNDERLINE => "Underline",
                    _ => unreachable!(),
                };
                c.push(LocalGet(3));
                input!(2);
                c.extend([
                    stat!(
                        STYLE,
                        &format!("is{kind}"),
                        "(Ljavax/swing/text/AttributeSet;)Z"
                    ),
                    I32Eqz,
                    stat!(
                        STYLE,
                        &format!("set{kind}"),
                        "(Ljavax/swing/text/MutableAttributeSet;Z)V"
                    ),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                I32Const(0),
                call!(
                    BASE,
                    if name == ALIGN {
                        "setParagraphAttributes"
                    } else {
                        "setCharacterAttributes"
                    },
                    APPLY
                ),
            ]);
        }
        _ => bail!("unsupported styled action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
