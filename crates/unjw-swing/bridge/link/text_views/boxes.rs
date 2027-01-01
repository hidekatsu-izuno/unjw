use super::*;
const VEC: &str = "java/util/Vector";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! children {
        () => {
            get!("children", "Ljava/util/Vector;")
        };
    }
    macro_rules! count {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "getViewCount", "()I")])
        };
    }
    macro_rules! axis {
        () => {
            c.extend([LocalGet(0), call!(tv::BOX_VIEW, "getAxis", "()I")])
        };
    }
    macro_rules! child {
        ($i:expr) => {
            c.extend([LocalGet(0), $i, call!(VIEW, "getView", v::CHILD)])
        };
    }
    match k {
        "getViewCount" => {
            children!();
            c.push(call!(VEC, "size", "()I"));
        }
        "getView" => {
            children!();
            c.extend([
                LocalGet(1),
                call!(VEC, "elementAt", "(I)Ljava/lang/Object;"),
            ]);
        }
        "replace" if n == tv::COMPOSITE => {
            locals.extend([I, PAYLOAD]);
            let views = l.classes.load(v::VIEWS)?;
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(2), I32Eqz, BrIf(1)]);
            child!(LocalGet(1));
            c.extend([
                LocalTee(5),
                call!(VIEW, "getParent", v::PARENT),
                LocalGet(0),
                RefEq,
                If(EMPTY),
                LocalGet(5),
                RefNull(NULL_REF),
                call!(VIEW, "setParent", v::SET_PARENT),
                End,
            ]);
            children!();
            c.extend([
                LocalGet(1),
                call!(VEC, "removeElementAt", "(I)V"),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(3),
                cast(views),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(3),
                cast(views),
                LocalGet(4),
                ArrayGet(views),
                LocalSet(5),
            ]);
            children!();
            c.extend([
                LocalGet(5),
                LocalGet(1),
                LocalGet(4),
                I32Add,
                call!(VEC, "insertElementAt", "(Ljava/lang/Object;I)V"),
                LocalGet(5),
                LocalGet(0),
                call!(VIEW, "setParent", v::SET_PARENT),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        "setParent" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(VIEW, k, v::SET_PARENT),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
            ]);
            count!();
            c.extend([
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(0),
                LocalGet(0),
                call!(VIEW, "getViewFactory", "()Ljavax/swing/text/ViewFactory;"),
                call!(n, "loadChildren", "(Ljavax/swing/text/ViewFactory;)V"),
                End,
            ]);
        }
        "loadChildren" => {
            locals.extend([PAYLOAD, I, I, PAYLOAD]);
            let views = l.classes.load(v::VIEWS)?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                LocalTee(2),
                call!(ELEMENT, "getElementCount", "()I"),
                LocalTee(3),
                l.new_array(views),
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(3),
                I32GeS,
                BrIf(1),
                LocalGet(5),
                cast(views),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                LocalGet(4),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;"),
                call!(v::FACTORY, "create", tv::CREATE),
                ArraySet(views),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(0),
                I32Const(0),
                I32Const(0),
                LocalGet(5),
                call!(VIEW, "replace", v::REPLACE),
            ]);
        }
        "getViewIndex" => {
            c.push(LocalGet(2));
            bias!("Backward");
            c.extend([
                RefEq,
                If(EMPTY),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                LocalSet(1),
                End,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getStartOffset", "()I"),
                I32LtS,
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
                I32GeS,
                I32Or,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(tv::COMPOSITE, "getViewIndexAtPosition", "(I)I"),
            ]);
        }
        "getAxis" => get!("axis", "I"),
        "setAxis" => {
            get!("axis", "I");
            c.extend([LocalGet(1), I32Ne, If(EMPTY)]);
            put!("axis", "I", LocalGet(1));
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                call!(VIEW, "preferenceChanged", v::CHANGED),
                End,
            ]);
        }
        "replace" if n == tv::BOX_VIEW => return super::box_layout::bind(l, class, m, c),
        "getWidth"
        | "getHeight"
        | "setSize"
        | "getAlignment"
        | "getPreferredSpan"
        | "getMinimumSpan"
        | "getMaximumSpan"
        | "childAllocation"
        | "getResizeWeight"
        | "preferenceChanged"
        | "baselineRequirements"
        | "baselineLayout"
        | "layoutMajorAxis"
        | "layoutMinorAxis"
        | "calculateMajorAxisRequirements"
        | "calculateMinorAxisRequirements"
        | "layout"
        | "getOffset"
        | "getSpan" => return super::box_layout::bind(l, class, m, c),
        "paint" => {
            locals.push(I);
            c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(3)]);
            count!();
            c.extend([I32GeS, BrIf(1)]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                LocalGet(3),
                LocalGet(2),
                call!(VIEW, "getChildAllocation", v::ALLOC),
                LocalGet(3),
                call!(tv::BOX_VIEW, "paintChild", tv::geometry::PAINT_CHILD),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        "modelToView" => {
            c.extend([
                LocalGet(0),
                call!(tv::BOX_VIEW, "isAllocationValid", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(2),
                LocalGet(0),
            ]);
            rect!(2, "width");
            c.push(F32ConvertI32S);
            rect!(2, "height");
            c.extend([F32ConvertI32S, call!(VIEW, "setSize", "(FF)V"), End]);

            locals.push(I);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                call!(VIEW, "getViewIndex", v::INDEX),
                LocalTee(4),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            child!(LocalGet(4));
            c.extend([
                LocalGet(1),
                LocalGet(0),
                LocalGet(4),
                LocalGet(2),
                call!(VIEW, "getChildAllocation", v::ALLOC),
                LocalGet(3),
                call!(VIEW, k, ONE_VIEW),
            ]);
        }
        "viewToModel" => {
            c.extend([
                LocalGet(0),
                call!(tv::BOX_VIEW, "isAllocationValid", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(3),
                LocalGet(0),
            ]);
            rect!(3, "width");
            c.push(F32ConvertI32S);
            rect!(3, "height");
            c.extend([F32ConvertI32S, call!(VIEW, "setSize", "(FF)V"), End]);

            locals.push(I);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(VIEW, "getViewIndex", v::AT),
                LocalTee(5),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                I32Const(-1),
                Return,
                End,
            ]);
            child!(LocalGet(5));
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(0),
                LocalGet(5),
                LocalGet(3),
                call!(VIEW, "getChildAllocation", v::ALLOC),
                LocalGet(4),
                call!(VIEW, k, v::TO_MODEL),
            ]);
        }
        "getFlowAxis" => {
            axis!();
            c.push(I32Eqz);
        }
        "getFlowStart" => c.push(I32Const(0)),
        "getFlowSpan" => get!("layoutSpan", "I"),
        "setLineSpacing" => put!("lineSpacing", "F", LocalGet(1)),
        "setJustification" => put!("justification", "I", LocalGet(1)),
        "setFirstLineIndent" => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            I32TruncSatF32S,
            store(class, slot(l, class, m, n, "firstLineIndent", "I")?),
        ]),
        "setPropertiesFromAttributes" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getAttributes", tv::ATTR),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    tv::COMPOSITE,
                    "setParagraphInsets",
                    "(Ljavax/swing/text/AttributeSet;)V"
                ),
            ]);
            for (name, ty) in [
                ("Justification", "I"),
                ("LineSpacing", "F"),
                ("FirstLineIndent", "F"),
            ] {
                let get = if name == "Justification" {
                    "getAlignment".to_owned()
                } else {
                    format!("get{name}")
                };
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    stat!(
                        attrs::STYLE,
                        &get,
                        &format!("(Ljavax/swing/text/AttributeSet;){ty}")
                    ),
                    call!(n, &format!("set{name}"), &format!("({ty})V")),
                ]);
            }
        }
        "getTabSet" => c.extend([
            LocalGet(0),
            call!(VIEW, "getAttributes", tv::ATTR),
            stat!(
                attrs::STYLE,
                k,
                "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/text/TabSet;"
            ),
        ]),
        _ => return super::geometry::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
