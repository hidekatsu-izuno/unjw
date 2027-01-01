//! Cascaded attributes and document callbacks for the HTML view hierarchy.
use super::*;
use css::{box_painter as bp, list_painter as lp};
use hv::{BLOCK, FORM, IMG, INLINE, LIST, PARA, styled as spec, table::ROW};
use unjw_swing::api::text::{DOC, DOC_EVENT};
mod image;
mod layout;
mod paint;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if n == spec::ALT
        || n == IMG && matches!(k, "getAltView" | "getPreferredSpan" | "paint" | "setSize")
    {
        return image::bind(l, class, m);
    }
    let parent = if n == ROW {
        tv::BOX_VIEW
    } else {
        hv::parent(n).context("HTML view superclass")?
    };
    if k.starts_with("calculate") || k == "layoutMinorAxis" {
        return layout::bind(l, class, m, parent);
    }
    if k.starts_with("paint") {
        return paint::bind(l, class, m, parent);
    }
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    ops!(l, class, m, n, c);
    macro_rules! base {
        () => {{
            let argc = l.signature(d)?.params.len() as u32;
            c.extend((0..=argc).map(LocalGet));
            c.push(direct!(parent, k, d));
        }};
    }
    macro_rules! update {
        () => {
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                call!(VIEW, "preferenceChanged", v::CHANGED),
            ])
        };
    }
    macro_rules! event {
        ($k:expr) => {
            Call(
                l.virtual_call(class, &method(DOC_EVENT, $k, "()I"), true)?
                    .0,
            )
        };
    }
    macro_rules! attrs {
        () => {
            c.extend([LocalGet(0), call!(n, "getAttributes", tv::ATTR)])
        };
    }
    match k {
        "getAttributes" => {
            get!("attr", spec::ATTRIBUTES);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                cast(class),
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                RefTestNonNull(HeapType::Concrete(l.classes.load(kit::DOC)?)),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(n, "getStyleSheet", kit::GET_SS),
                LocalGet(0),
                call!(css::SHEET, "getViewAttributes", css::view::GET),
                Else,
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getAttributes", tv::ATTR),
                End,
                store(class, slot(l, class, m, n, "attr", spec::ATTRIBUTES)?),
                End,
            ]);
            get!("attr", spec::ATTRIBUTES);
        }
        "setPropertiesFromAttributes" => {
            if n == LIST {
                base!();
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(n, "getStyleSheet", kit::GET_SS),
                ]);
                attrs!();
                c.extend([
                    call!(css::SHEET, "getListPainter", lp::GET_LIST),
                    store(
                        class,
                        slot(l, class, m, n, "listPainter", spec::LIST_PAINTER)?,
                    ),
                ]);
            } else {
                put!("attr", spec::ATTRIBUTES, RefNull(NULL_REF));
                if n == IMG {
                    attrs!();
                    c.push(Drop);
                } else {
                    locals.push(PAYLOAD);
                    if n == PARA {
                        base!();
                    }
                    c.extend([
                        LocalGet(0),
                        call!(VIEW, "getDocument", GET_DOC),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(kit::DOC)?)),
                        I32Eqz,
                        If(E),
                        Return,
                        End,
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(n, "getStyleSheet", kit::GET_SS),
                    ]);
                    attrs!();
                    c.extend([
                        call!(css::SHEET, "getBoxPainter", bp::GET_BOX),
                        LocalTee(1),
                        store(class, slot(l, class, m, n, "painter", spec::BOX_PAINTER)?),
                        LocalGet(0),
                    ]);
                    for side in 1..=4 {
                        c.extend([
                            LocalGet(1),
                            I32Const(side),
                            LocalGet(0),
                            call!(bp::BOX, "getInset", bp::INSET),
                            I32TruncSatF32S,
                            I32Extend16S,
                        ]);
                    }
                    c.push(call!(tv::COMPOSITE, "setInsets", "(SSSS)V"));
                    if n == PARA {
                        attrs!();
                        key!(css::KEY, "TEXT_ALIGN", css::KEY_TYPE);
                        c.extend([
                            call!(a::ATTR, "getAttribute", a::GET),
                            LocalTee(1),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            LocalGet(1),
                            call!(OBJ, "toString", css::GET_TEXT),
                            LocalSet(1),
                        ]);
                        for (value, align) in
                            [("left", 0), ("center", 1), ("right", 2), ("justify", 3)]
                        {
                            c.extend([
                                lit!(value),
                                LocalGet(1),
                                call!(STR, "equals", a::BOOL),
                                If(E),
                                LocalGet(0),
                                I32Const(align),
                                call!(tv::PARAGRAPH, "setJustification", "(I)V"),
                                End,
                            ]);
                        }
                        c.push(End);
                    }
                }
            }
        }
        "setParent" => {
            if n == IMG {
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getParent", v::PARENT),
                    LocalGet(1),
                    RefEq,
                    I32Eqz,
                    If(E),
                ]);
                put!("attr", spec::ATTRIBUTES, RefNull(NULL_REF));
                c.push(End);
            }
            base!();
            if n != IMG {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    call!(n, "setPropertiesFromAttributes", "()V"),
                    End,
                ]);
            }
        }
        "changedUpdate" => {
            base!();
            if matches!(n, IMG | INLINE) {
                if n == IMG {
                    put!("altView", v::VIEW_TYPE, RefNull(NULL_REF));
                }
                put!("attr", spec::ATTRIBUTES, RefNull(NULL_REF));
                update!();
            } else {
                locals.push(I);
                c.extend([
                    LocalGet(1),
                    event!("getOffset"),
                    LocalTee(4),
                    LocalGet(0),
                    call!(VIEW, "getStartOffset", "()I"),
                    I32LeS,
                    LocalGet(4),
                    LocalGet(1),
                    event!("getLength"),
                    I32Add,
                    LocalGet(0),
                    call!(VIEW, "getEndOffset", "()I"),
                    I32GeS,
                    I32And,
                    If(E),
                    LocalGet(0),
                    call!(n, "setPropertiesFromAttributes", "()V"),
                    End,
                ]);
            }
        }
        "removeUpdate" if n == PARA => {
            base!();
            locals.push(I);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                LocalTee(4),
                I32Const(1),
                I32GtS,
                If(E),
                LocalGet(1),
                event!("getOffset"),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32GeS,
                LocalGet(0),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                call!(VIEW, "getView", v::CHILD),
                call!(VIEW, "getEndOffset", "()I"),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32GtS,
                I32Or,
                If(E),
            ]);
            update!();
            c.extend([End, End]);
        }
        "modelToView" => {
            locals.push(I);
            c.push(LocalGet(3));
            key!(BIAS, "Forward", "Ljavax/swing/text/Position$Bias;");
            c.extend([
                RefEq,
                LocalGet(0),
                call!(tv::BOX_VIEW, "getAxis", "()I"),
                I32And,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                I32GtS,
                I32And,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32LtS,
                I32And,
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(tv::COMPOSITE, "getViewIndexAtPosition", "(I)I"),
                LocalTee(4),
                I32Const(0),
                I32GtS,
                LocalGet(4),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32LtS,
                I32And,
                If(E),
                LocalGet(0),
                LocalGet(4),
                call!(VIEW, "getView", v::CHILD),
                call!(VIEW, "getStartOffset", "()I"),
                LocalGet(1),
                I32Eq,
                LocalGet(0),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                call!(VIEW, "getView", v::CHILD),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PARA)?)),
                I32And,
                If(E),
                lit!("\n"),
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                I32Const(1),
                Call(
                    l.virtual_call(
                        class,
                        &method(DOC, "getText", "(II)Ljava/lang/String;"),
                        true,
                    )?
                    .0,
                ),
                call!(STR, "equals", a::BOOL),
                I32Eqz,
                If(E),
            ]);
            key!(BIAS, "Backward", "Ljavax/swing/text/Position$Bias;");
            c.extend([LocalSet(3), End, End, End, End]);
            base!();
        }
        "getMaximumSpan" if n == FORM => {
            base!();
            locals.push(F);
            c.extend([
                LocalSet(2),
                LocalGet(0),
                call!(tv::COMPONENT, "getComponent", "()Ljava/awt/Component;"),
                RefIsNull,
                If(E),
                LocalGet(2),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(VIEW, "getPreferredSpan", v::AXIS),
            ]);
        }
        "preferenceChanged" => {
            base!();
            c.extend([LocalGet(3), If(E)]);
            get!("this$0", hv::table::OUTER);
            c.extend([call!(hv::TABLE_VIEW, "invalidateGrid", "()V"), End]);
        }
        _ => base!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
