//! Synth image icons, image painters and the XML style's painter dispatcher.
use super::*;
use s::image as im;
use unjw_swing::api::icon;
const TOOLKIT: &str = "java/awt/Toolkit";
const IMG: &str = "()Ljava/awt/Image;";
const DRAW: &str = "(Ljava/awt/Image;IIIIIIIILjava/awt/image/ImageObserver;)Z";

pub(super) fn emit<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    target: &mut Vec<W<'static>>,
) -> Result<()> {
    let _n = m.class.as_str();
    let mut c = vec![];
    ops!(l, class, m, _n, c);
    for (tag, ty, sig) in [
        (10, im::LAZY, im::NEW_ICON),
        (11, im::IMAGE, im::NEW_PAINTER),
    ] {
        let id = l.allocate(class, ty)?;
        let init = l
            .construct(class, &method(ty, "<init>", sig), id, id)?
            .context("XML image resource")?;
        c.extend([
            LocalGet(0),
            I32Const(tag),
            I32Eq,
            If(EMPTY),
            Call(l.initialize(id)),
            l.new_object(id),
            LocalTee(8),
            LocalGet(7),
        ]);
        if tag == 10 {
            c.extend([
                LocalGet(1),
                static_call!(STRING, "valueOf", "([C)Ljava/lang/String;"),
                call!(
                    "java/lang/Class",
                    "getResource",
                    "(Ljava/lang/String;)Ljava/net/URL;"
                ),
            ]);
        } else {
            c.extend((2..=5).map(LocalGet));
        }
        c.extend([Call(init), LocalGet(8), Return, End]);
    }
    c.extend([LocalGet(0), I32Const(12), I32GeS, If(EMPTY), LocalGet(7)]);
    c.extend((2..=5).map(LocalGet));
    c.extend([
        LocalGet(0),
        I32Const(12),
        I32Sub,
        call!(im::IMAGE, "configure", im::SET_DEST),
        LocalGet(7),
        Return,
        End,
    ]);
    target.extend(c);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    match (n, k) {
        (im::LAZY, "<init>") => {
            let base = l.classes.load(icon::IMAGE_ICON)?;
            let init = l
                .construct(class, &method(icon::IMAGE_ICON, k, "()V"), base, class)?
                .context("lazy image icon")?;
            c.extend([LocalGet(0), Call(init)]);
            put!("location", im::URL, LocalGet(1));
        }
        (im::LAZY, "getImage") => {
            get!("location", im::URL);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                static_call!(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
            ]);
            get!("location", im::URL);
            c.extend([
                call!(TOOLKIT, "getImage", "(Ljava/net/URL;)Ljava/awt/Image;"),
                call!(icon::IMAGE_ICON, "setImage", "(Ljava/awt/Image;)V"),
            ]);
            put!("location", im::URL, RefNull(NULL_REF));
            c.extend([
                End,
                LocalGet(0),
                Call(
                    l.special_call(class, &method(icon::IMAGE_ICON, k, d), false)?
                        .0,
                ),
            ]);
        }
        (im::LAZY, _) => {
            c.extend([LocalGet(0), call!(n, "getImage", IMG), RefIsNull, If(EMPTY)]);
            if k != "paintIcon" {
                c.push(I32Const(0))
            }
            c.extend([Return, End, LocalGet(0)]);
            if k == "paintIcon" {
                c.extend((1..=4).map(LocalGet))
            }
            c.push(Call(
                l.special_call(class, &method(icon::IMAGE_ICON, k, d), false)?
                    .0,
            ));
        }
        (im::IMAGE, "<init>" | "configure") => {
            let arr = l.classes.load("[I")?;
            let init = k == "<init>";
            if init {
                put!("icon", icon::ICON_TYPE, LocalGet(1));
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(15),
                    l.new_array(arr),
                    store(class, slot(l, class, m, n, "params", "[I")?),
                ]);
            }
            for i in if init { 0..4 } else { 4..9 } {
                get!("params", "[I");
                c.extend([
                    cast(arr),
                    I32Const(i),
                    LocalGet((if init { i + 2 } else { i - 3 }) as u32),
                    ArraySet(arr),
                ]);
            }
        }
        (im::IMAGE, "paintImage") => {
            locals.push(PAYLOAD);
            let arr = l.classes.load("[I")?;
            get!("icon", icon::ICON_TYPE);
            c.extend([
                call!(icon::IMAGE_ICON, "getImage", IMG),
                LocalTee(6),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            for i in 9..15 {
                get!("params", "[I");
                c.extend([cast(arr), I32Const(i)]);
                if i < 13 {
                    c.push(LocalGet((i - 7) as u32));
                } else {
                    get!("icon", icon::ICON_TYPE);
                    c.push(call!(
                        icon::IMAGE_ICON,
                        if i == 13 {
                            "getIconWidth"
                        } else {
                            "getIconHeight"
                        },
                        "()I"
                    ));
                }
                c.push(ArraySet(arr));
            }
            get!("params", "[I");
            c.extend([
                cast(arr),
                LocalGet(1),
                LocalGet(6),
                RefFunc(
                    l.virtual_call(
                        class,
                        &method("java/awt/Graphics", "drawImage", DRAW),
                        false,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingSynthImage)),
            ]);
        }
        (im::DELEGATE, "<init>") => {}
        (im::DELEGATE, _) => {
            let idx = match d {
                s::TAB => 9,
                s::ORIENT => 8,
                _ => 7,
            };
            locals.push(PAYLOAD);
            let name = k.strip_prefix("paint").unwrap_or(k).to_ascii_lowercase();
            for candidate in [format!("painter.{name}"), "painter".to_string()] {
                c.extend([
                    LocalGet(1),
                    call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                    LocalGet(1),
                    lit!(candidate),
                    call!(s::STYLE, "get", s::READ),
                    LocalTee(idx),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(im::IMAGE)?)),
                    If(EMPTY),
                    LocalGet(idx),
                ]);
                c.extend((2..=6).map(LocalGet));
                c.extend([call!(im::IMAGE, "paintImage", im::PAINT), Return, End]);
            }
        }
        _ => bail!("unknown image painter {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
