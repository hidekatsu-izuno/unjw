use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = f::STRATEGY;
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    match k {
        "<init>" => {}
        "getLogicalView" => field(
            l.classes.load(tv::FLOW)?,
            read_slot(l, class, m, tv::FLOW, "layoutPool", v::VIEW_TYPE)?,
            1,
            &mut c,
        ),
        "insertUpdate" | "removeUpdate" | "changedUpdate" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                call!(VIEW, "preferenceChanged", v::CHANGED),
                Return,
                End,
                LocalGet(1),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(4),
            ]);
            for key in ["x", "y", "width", "height"] {
                rect!(3, key);
            }
            c.push(call!(AWT, "repaint", "(IIII)V"));
        }
        "createView" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(n, "getLogicalView", f::LOGICAL_VIEW),
                LocalTee(5),
                LocalGet(5),
                LocalGet(2),
            ]);
            bias!("Forward");
            c.extend([
                call!(VIEW, "getViewIndex", v::INDEX),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(5),
                call!(VIEW, "getStartOffset", "()I"),
                LocalGet(2),
                I32Eq,
                If(EMPTY),
                LocalGet(5),
                Return,
                End,
                LocalGet(5),
                LocalGet(2),
                LocalGet(5),
                call!(VIEW, "getEndOffset", "()I"),
                call!(VIEW, "createFragment", tv::FRAGMENT),
            ]);
        }
        "layout" => {
            locals.extend([I, I, I, I, I, PAYLOAD, I]);
            // Preserve row identity where possible. Reflow from the first logical
            // child and remove any rows no longer required after the last break.
            c.extend([
                LocalGet(1),
                call!(VIEW, "getStartOffset", "()I"),
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                call!(n, "getLogicalView", f::LOGICAL_VIEW),
                LocalTee(7),
                LocalGet(2),
            ]);
            bias!("Forward");
            c.extend([
                call!(VIEW, "getViewIndex", v::INDEX),
                LocalTee(8),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(8),
                LocalGet(7),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(7),
                LocalGet(8),
                call!(VIEW, "getView", v::CHILD),
                LocalGet(7),
                call!(VIEW, "setParent", v::SET_PARENT),
                LocalGet(8),
                I32Const(1),
                I32Add,
                LocalSet(8),
                Br(0),
                End,
                End,
                End,
                LocalGet(1),
                call!(VIEW, "getEndOffset", "()I"),
                LocalSet(3),
                LocalGet(1),
                call!(VIEW, "getViewCount", "()I"),
                LocalSet(4),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(3),
                I32GeS,
                BrIf(1),
                LocalGet(5),
                LocalGet(4),
                I32GeS,
                If(EMPTY),
                LocalGet(1),
                LocalGet(1),
                call!(tv::FLOW, "createRow", v::PARENT),
                call!(VIEW, "append", v::SET_PARENT),
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(5),
                LocalGet(2),
                call!(n, "layoutRow", f::LAYOUT_ROW),
                LocalSet(6),
                LocalGet(5),
                I32Const(1),
                I32Add,
                LocalSet(5),
                LocalGet(6),
                LocalGet(2),
                I32LeS,
                BrIf(1),
                LocalGet(6),
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(5),
                LocalGet(4),
                I32LtS,
                If(EMPTY),
                LocalGet(1),
                LocalGet(5),
                LocalGet(4),
                LocalGet(5),
                I32Sub,
                RefNull(NULL_REF),
                call!(VIEW, "replace", v::REPLACE),
                End,
            ]);
        }
        "layoutRow" | "adjustRow" => {
            let adjust = k == "adjustRow";
            let row = if adjust { 5 } else { 4 };
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                LocalGet(2),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(row),
                LocalGet(2),
            ]);
            if adjust {
                c.extend([
                    I32Const(-1),
                    LocalGet(row),
                    call!(VIEW, "getViewCount", "()I"),
                ]);
            } else {
                c.extend([LocalGet(3), LocalGet(1), call!(VIEW, "getEndOffset", "()I")]);
            }
            c.extend([LocalGet(1), call!(tv::FLOW, "getFlowAxis", "()I")]);
            if adjust {
                c.extend([LocalGet(4), LocalGet(3)]);
            } else {
                for key in ["getFlowStart", "getFlowSpan"] {
                    c.extend([LocalGet(1), LocalGet(2), call!(tv::FLOW, key, "(I)I")]);
                }
            }
            c.extend([
                RefFunc(vf!(n, "createView", f::CREATE_VIEW)),
                RefFunc(vf!(VIEW, "getView", v::CHILD)),
                RefFunc(l.call(class, &method(n, "offset", f::OFFSET), false)?),
                RefFunc(vf!(VIEW, "getBreakWeight", "(IFF)I")),
                RefFunc(l.call(class, &method(n, "width", f::WIDTH), false)?),
                RefFunc(vf!(VIEW, "breakView", "(IIFF)Ljavax/swing/text/View;")),
                RefFunc(l.call(class, &method(n, "commit", f::COMMIT), false)?),
                Call(l.import(Import::SwingTextFlowRow)),
            ]);
            if adjust {
                c.push(Drop);
            }
        }
        "offset" => c.extend([
            LocalGet(1),
            If(BlockType::Result(I)),
            LocalGet(0),
            call!(VIEW, "getEndOffset", "()I"),
            Else,
            LocalGet(0),
            call!(VIEW, "getStartOffset", "()I"),
            End,
        ]),
        "width" => {
            let tabable = "javax/swing/text/TabableView";
            c.extend([
                LocalGet(2),
                I32Eqz,
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(tabable)?)),
                I32And,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(tv::TAB)?)),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                Else,
                RefNull(NULL_REF),
                End,
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            tabable,
                            "getTabbedSpan",
                            "(FLjavax/swing/text/TabExpander;)F",
                        ),
                        true,
                    )?
                    .0,
                ),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                call!(VIEW, "getPreferredSpan", v::AXIS),
            ]);
        }
        "commit" => {
            // Install the row in one replace call so observers see complete rows.
            let views = l.classes.load(v::VIEWS)?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(2),
                l.new_array(views),
                Return,
                End,
                LocalGet(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                LocalGet(1),
                call!(VIEW, "replace", v::REPLACE),
                Else,
                LocalGet(1),
                cast(views),
                LocalGet(2),
                LocalGet(3),
                ArraySet(views),
                End,
                LocalGet(1),
            ]);
        }
        _ => bail!("unknown flow strategy {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
