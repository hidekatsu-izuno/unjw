//! Guest TagAction methods call the owning reader virtually so applications
//! can extend either a registered action or the protected insertion hooks.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let reader = l.classes.load(READER)?;
    let start = k == "start";
    let r = if start { 3 } else { 2 };
    let tmp = r + 1;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ATTR | MUT))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(reader, read_slot(l, class, m, READER, $k, $d)?, r, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(r),
                cast(reader),
                $v,
                store(reader, slot(l, class, m, READER, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! key {
        ($t:expr,$k:expr) => {
            key(l, class, m, $t, $k, &mut c)?
        };
    }
    macro_rules! is {
        ($k:expr) => {{
            c.push(LocalGet(1));
            key!(h::TAG, $k);
            c.push(RefEq);
        }};
    }
    macro_rules! close {
        () => {{
            c.push(LocalGet(r));
            key!(h::TAG, "IMPLIED");
            c.push(call!(READER, "blockClose", action::END));
        }};
    }
    macro_rules! open {
        ($a:expr) => {{
            c.push(LocalGet(r));
            key!(h::TAG, "IMPLIED");
            c.extend([LocalGet($a), call!(READER, "blockOpen", action::START)]);
        }};
    }
    if k == "<init>" {
        if n == action::ACTION {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "reader", action::OWNER)?),
            ]);
        } else {
            let base = match n {
                action::PARA | action::PRE => action::BLOCK,
                action::FORM => action::SPECIAL,
                action::ANCHOR | action::CONVERT => action::CHARACTER,
                _ => action::ACTION,
            };
            let id = l.classes.load(base)?;
            let ctor = l
                .construct(class, &method(base, k, action::INIT), id, class)?
                .context("HTML tag action base")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        c.push(End);
        return Ok(Body::new(vec![], c));
    }
    let mut locals = vec![PAYLOAD; 2];
    if n == action::CONVERT && start {
        locals.push(PAYLOAD);
    }
    if n == action::FORM && start {
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I]);
    }
    field(
        class,
        read_slot(l, class, m, action::ACTION, "reader", action::OWNER)?,
        0,
        &mut c,
    );
    c.push(LocalSet(r));
    match n {
        action::ACTION => {}
        action::BLOCK | action::PARA | action::PRE => {
            if n == action::PRE {
                if !start {
                    close!();
                }
                put!("inPre", "Z", I32Const(start as i32));
            }
            if n == action::PARA && start {
                get!("inPre", "Z");
                is!("P");
                c.extend([I32And, If(E)]);
                close!();
                c.push(End);
                c.push(LocalGet(2));
                key!(h::ATTRIBUTE, "ALIGN");
                c.extend([
                    call!(ATTR, "getAttribute", GET),
                    LocalTee(tmp),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                    If(E),
                    LocalGet(2),
                ]);
                key!(css::KEY, "TEXT_ALIGN");
                c.extend([
                    call!(ATTR, "isDefined", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(r),
                    call!(READER, "ownerDocument", action::GET_DOC),
                    call!(DOC, "getStyleSheet", html_kit::GET_SS),
                    LocalGet(2),
                ]);
                key!(css::KEY, "TEXT_ALIGN");
                c.extend([
                    LocalGet(tmp),
                    call!(STR, "toLowerCase", "()Ljava/lang/String;"),
                    call!(css::SHEET, "addCSSAttribute", css::ADD_CSS),
                    End,
                    End,
                ]);
            }
            c.extend([LocalGet(r), LocalGet(1)]);
            if start {
                c.extend([LocalGet(2), call!(READER, "blockOpen", action::START)]);
            } else {
                c.push(call!(READER, "blockClose", action::END));
            }
            if n == action::PARA {
                put!("inParagraph", "Z", I32Const(start as i32));
                if !start {
                    get!("inPre", "Z");
                    is!("P");
                    c.extend([I32And, If(E)]);
                    new(l, class, SIMPLE, tmp, &mut c)?;
                    c.push(LocalGet(tmp));
                    key!(css::KEY, "WHITE_SPACE");
                    c.extend([lit!("pre"), call!(SIMPLE, "addAttribute", ADD)]);
                    open!(tmp);
                    c.push(End);
                }
            } else if n == action::PRE && start {
                c.push(LocalGet(2));
                key!(css::KEY, "WHITE_SPACE");
                c.extend([lit!("pre"), call!(MUT, "addAttribute", ADD)]);
                open!(2);
            } else if n == action::BLOCK {
                is!("FORM");
                c.push(If(E));
                if start {
                    new(l, class, TABLE, tmp, &mut c)?;
                    put!("radioGroups", action::TABLE, LocalGet(tmp));
                } else {
                    put!("radioGroups", action::TABLE, RefNull(NULL_REF));
                }
                c.push(End);
            }
        }
        action::ANCHOR | action::CONVERT | action::CHARACTER => {
            if start {
                if n == action::ANCHOR {
                    put!("emptyAnchor", "Z", I32Const(1));
                }
                c.extend([
                    LocalGet(r),
                    call!(READER, "pushCharacterStyle", "()V"),
                    LocalGet(2),
                    lit!("_implied_"),
                    call!(MUT, "removeAttribute", ADD_ELEMENT),
                ]);
                get!("charAttr", action::MUTABLE);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(ATTR, "copyAttributes", PARENT),
                    call!(MUT, "addAttribute", ADD),
                ]);
                get!("styleAttributes", SET);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                get!("charAttr", action::MUTABLE);
                get!("styleAttributes", SET);
                c.extend([call!(MUT, "addAttributes", ALL), End]);
                if n == action::CONVERT {
                    get!("charAttr", action::MUTABLE);
                    c.extend([
                        LocalSet(tmp),
                        LocalGet(r),
                        call!(READER, "ownerDocument", action::GET_DOC),
                        LocalSet(tmp + 1),
                    ]);
                    super::super::css::inline::apply_for_doc(l, class, m, &mut c, tmp, 1, tmp + 1)?;
                }
                c.extend([
                    LocalGet(r),
                    LocalGet(1),
                    LocalGet(2),
                    I32Const(0),
                    call!(READER, "appendStart", html_kit::START),
                ]);
            } else {
                if n == action::ANCHOR {
                    get!("emptyAnchor", "Z");
                    c.extend([
                        If(E),
                        LocalGet(r),
                        lit!("\n"),
                        call!(STR, "toCharArray", "()[C"),
                        I32Const(0),
                        I32Const(1),
                        call!(READER, "addContent", "([CII)V"),
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(r),
                    call!(READER, "popCharacterStyle", "()V"),
                    LocalGet(r),
                    LocalGet(1),
                    I32Const(0),
                    call!(READER, "appendEnd", html_kit::STOP),
                ]);
            }
        }
        action::INDEX | action::SPECIAL | action::HIDDEN => {
            if n == action::INDEX {
                new(l, class, SIMPLE, tmp, &mut c)?;
                open!(tmp);
            }
            if start {
                c.extend([
                    LocalGet(r),
                    LocalGet(1),
                    LocalGet(2),
                    call!(READER, "addSpecialElement", action::START),
                ]);
            } else {
                is!("APPLET");
                is!("SCRIPT");
                c.extend([I32Or, If(E)]);
                new(l, class, SIMPLE, tmp, &mut c)?;
                c.push(LocalGet(tmp));
                key!(h::ATTRIBUTE, "ENDTAG");
                c.extend([
                    lit!("true"),
                    call!(SIMPLE, "addAttribute", ADD),
                    LocalGet(r),
                    LocalGet(1),
                    LocalGet(tmp),
                    call!(READER, "addSpecialElement", action::START),
                    End,
                ]);
            }
            if n == action::INDEX {
                close!();
            }
            if n == action::HIDDEN {
                is!("SCRIPT");
                c.extend([If(E), LocalGet(r), LocalGet(1)]);
                if start {
                    c.extend([
                        LocalGet(2),
                        I32Const(0),
                        call!(READER, "appendStart", html_kit::START),
                    ]);
                } else {
                    c.extend([I32Const(0), call!(READER, "appendEnd", html_kit::STOP)]);
                }
                c.push(End);
            }
        }
        action::FORM => forms::emit(l, class, m, reader, r, &mut c)?,
        _ => bail!("unknown HTML action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
