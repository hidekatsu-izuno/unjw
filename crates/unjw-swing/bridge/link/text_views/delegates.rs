//! Basic L&F delegates for fields, areas and editor panes.
use super::*;
use tv::{delegates as ui, flow as f};
use unjw_swing::api::{editor_kit as ek, laf, text};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if n == ui::ROOT {
        return root::bind(l, class, m, c);
    }
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! make {
        ($ty:expr, $sig:expr $(, $arg:expr)*) => {{
            let ty = l.allocate(class, $ty)?;
            let ctor = l.construct(class, &method($ty, "<init>", $sig), ty, ty)?
                .context("text UI view")?;
            c.extend([l.new_object(ty), LocalTee(2), $($arg,)* Call(ctor), LocalGet(2), Return]);
        }}
    }
    let (prefix, parent) = match n {
        ui::FIELD_INTL | ui::AREA_INTL => ("", tv::PARAGRAPH),
        ui::GLYPH_INTL => ("", tv::GLYPH),
        _ => {
            let &(_, key, base) = ui::PREFIXES
                .iter()
                .find(|&&(ty, _, _)| ty == n)
                .context("text delegate")?;
            (key, base)
        }
    };
    match k {
        "<init>" => {
            let base = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, k, d), base, class)?
                .context("text delegate parent")?;
            c.push(LocalGet(0));
            if d == tv::INIT_VIEW {
                c.push(LocalGet(1));
            }
            c.push(Call(ctor));
        }
        "createUI" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, n)?;
            let ctor = l
                .construct(class, &method(n, "<init>", "()V"), ty, ty)?
                .context("text delegate")?;
            c.extend([l.new_object(ty), LocalTee(1), Call(ctor), LocalGet(1)]);
        }
        "getPropertyPrefix" => c.push(lit!(prefix)),
        "getEditorKit" => c.extend([
            LocalGet(0),
            call!(f::BASIC_UI, "getComponent", f::COMPONENT),
            call!(ek::PANE, "getEditorKit", ek::GET_KIT),
        ]),
        "getMinimumSpan" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(VIEW, "getPreferredSpan", v::AXIS),
        ]),
        "getFlowSpan" => {
            if n == ui::AREA_INTL {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getContainer", v::HOST),
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(text::AREA)?)),
                    If(EMPTY),
                    LocalGet(2),
                    call!(text::AREA, "getLineWrap", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                    I32Const(i32::MAX),
                    Return,
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    direct!(tv::PARAGRAPH, k, d),
                ]);
            } else {
                c.push(I32Const(i32::MAX));
            }
        }
        "create" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            if n == ui::PASSWORD {
                make!(tv::plain::PASSWORD_VIEW, tv::INIT_VIEW, LocalGet(1));
            } else {
                c.extend([
                    LocalGet(1),
                    call!(ELEMENT, "getDocument", GET_DOC),
                    lit!("i18n"),
                    call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Boolean")?)),
                    If(EMPTY),
                    LocalGet(3),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    If(EMPTY),
                    LocalGet(1),
                    call!(ELEMENT, "getName", f::STRING),
                    LocalSet(3),
                    lit!("content"),
                    LocalGet(3),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                make!(
                    if n == ui::FIELD {
                        ui::GLYPH_INTL
                    } else {
                        ui::AREA_INTL
                    },
                    tv::INIT_VIEW,
                    LocalGet(1)
                );
                c.extend([
                    End,
                    lit!("paragraph"),
                    LocalGet(3),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                if n == ui::FIELD {
                    make!(ui::FIELD_INTL, tv::INIT_VIEW, LocalGet(1));
                } else {
                    make!(tv::BOX_VIEW, tv::AXIS_INIT, LocalGet(1), I32Const(1));
                }
                c.push(End);
                if n == ui::AREA {
                    c.extend([RefNull(NULL_REF), Return]);
                }
                c.extend([End, End]);
                if n == ui::FIELD {
                    make!(tv::plain::FIELD_VIEW, tv::INIT_VIEW, LocalGet(1));
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(f::BASIC_UI, "getComponent", f::COMPONENT),
                        LocalTee(3),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(text::AREA)?)),
                        If(EMPTY),
                        LocalGet(3),
                        call!(text::AREA, "getLineWrap", "()Z"),
                        If(EMPTY),
                    ]);
                    make!(
                        tv::wrapped::WRAPPED,
                        tv::wrapped::WITH_WORDS,
                        LocalGet(1),
                        LocalGet(3),
                        call!(text::AREA, "getWrapStyleWord", "()Z")
                    );
                    c.push(End);
                    make!(tv::plain::PLAIN_VIEW, tv::INIT_VIEW, LocalGet(1));
                    c.extend([End, RefNull(NULL_REF)]);
                }
            }
        }
        "getBaselineResizeBehavior" => {
            let kind =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let ty = l.classes.load_builtin(kind);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(laf::UI, k, d),
                Drop,
                Call(l.initialize(ty)),
                GlobalGet(
                    l.object_constant(
                        kind,
                        if n == ui::AREA {
                            "CONSTANT_ASCENT"
                        } else {
                            "CENTER_OFFSET"
                        },
                    )
                    .index,
                ),
            ]);
        }
        "getBaseline" => {
            locals.extend([PAYLOAD, I, PAYLOAD]);
            let insets = "java/awt/Insets";
            let ty = l.classes.load(insets)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(laf::UI, k, d),
                Drop,
                LocalGet(1),
                call!("javax/swing/JComponent", "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
            ]);
            field(ty, read_slot(l, class, m, insets, "top", "I")?, 4, &mut c);
            c.push(LocalSet(5));
            if n == ui::FIELD {
                c.extend([LocalGet(3), LocalGet(5), I32Sub]);
                field(
                    ty,
                    read_slot(l, class, m, insets, "bottom", "I")?,
                    4,
                    &mut c,
                );
                c.extend([
                    I32Sub,
                    LocalTee(3),
                    I32Const(0),
                    I32LeS,
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    call!(f::BASIC_UI, "getRootView", f::ROOT),
                    I32Const(0),
                    call!(VIEW, "getView", v::CHILD),
                    LocalTee(6),
                    RefIsNull,
                    If(EMPTY),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(5),
                    LocalGet(3),
                    LocalGet(6),
                    I32Const(1),
                    call!(VIEW, "getPreferredSpan", v::AXIS),
                    I32TruncSatF32S,
                    I32Sub,
                    I32Const(2),
                    I32DivS,
                    I32Add,
                    LocalSet(5),
                ]);
            }
            c.extend([
                LocalGet(5),
                LocalGet(1),
                LocalGet(1),
                call!(AWT, "getFont", tv::FONT),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                call!(METRICS, "getAscent", "()I"),
                I32Add,
            ]);
        }
        _ => bail!("basic text delegate {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
pub(super) mod display;
mod root;
