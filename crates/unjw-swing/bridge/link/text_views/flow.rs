//! Keep the model's logical children separate from the physical rows.
use super::*;
use tv::flow as f;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! make {
        ($name:expr,$id:expr) => {{
            let ty = l.allocate(class, $name)?;
            let init = l
                .construct(class, &method($name, "<init>", tv::INIT_VIEW), ty, ty)?
                .context("flow child")?;
            c.extend([
                l.new_object(ty),
                LocalTee($id),
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                Call(init),
            ]);
        }};
    }
    macro_rules! pool {
        () => {
            field(
                l.classes.load(tv::FLOW)?,
                read_slot(l, class, m, tv::FLOW, "layoutPool", v::VIEW_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! strategy {
        () => {
            get!("strategy", f::STRATEGY_TYPE)
        };
    }
    match (n, k) {
        (f::STRATEGY, _) => return strategy::bind(l, class, m, c),
        (f::BASIC_UI | f::DEFAULT_UI, _) => return ui::bind(l, class, m, c),
        (f::LOGICAL | f::ROW, "<init>") => {
            let base = l.classes.load(tv::BOX_VIEW)?;
            let ctor = l
                .construct(class, &method(tv::BOX_VIEW, k, tv::AXIS_INIT), base, class)?
                .context("flow box superclass")?;
            c.extend([LocalGet(0), LocalGet(1), I32Const(0), Call(ctor)]);
        }
        (f::ROW, "loadChildren") => {}
        (f::ROW, "getStartOffset" | "getEndOffset") => {
            locals.push(I);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                LocalTee(1),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                direct!(tv::BOX_VIEW, k, d),
                Return,
                End,
                LocalGet(0),
            ]);
            if k == "getStartOffset" {
                c.push(I32Const(0));
            } else {
                c.extend([LocalGet(1), I32Const(1), I32Sub]);
            }
            c.extend([call!(VIEW, "getView", v::CHILD), call!(VIEW, k, d)]);
        }
        (f::LOGICAL, "loadChildren" | "getViewIndex") => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "isLeaf", "()Z"),
                If(EMPTY),
            ]);
            if k == "getViewIndex" {
                c.extend([
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    direct!(tv::BOX_VIEW, k, d),
                ]);
            } else {
                locals.push(PAYLOAD);
                make!(tv::LABEL, 2);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(VIEW, "append", v::SET_PARENT),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    direct!(tv::BOX_VIEW, k, d),
                ]);
            }
        }
        (tv::PARAGRAPH, "createRow") => {
            locals.push(PAYLOAD);
            make!(f::ROW, 1);
            c.push(LocalGet(1));
        }
        (tv::PARAGRAPH, "getLayoutViewCount") => {
            pool!();
            c.push(call!(VIEW, "getViewCount", "()I"));
        }
        (tv::PARAGRAPH, "getLayoutView") => {
            pool!();
            c.extend([LocalGet(1), call!(VIEW, "getView", v::CHILD)]);
        }
        (_, "setParent") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(tv::BOX_VIEW, k, d),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
            ]);
            pool!();
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            pool!();
            c.extend([RefNull(NULL_REF), call!(VIEW, k, d), End, End]);
        }
        (_, "loadChildren") => {
            locals.push(PAYLOAD);
            pool!();
            c.extend([RefIsNull, If(EMPTY)]);
            make!(f::LOGICAL, 2);
            put!("layoutPool", v::VIEW_TYPE, LocalGet(2));
            c.push(End);
            pool!();
            c.extend([LocalGet(0), call!(VIEW, "setParent", v::SET_PARENT)]);
            strategy!();
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                call!(f::STRATEGY, "insertUpdate", f::FLOW_UPDATE),
            ]);
        }
        (_, "getViewIndex") => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            bias!("Backward");
            c.extend([RefEq, I32Sub, call!(n, "getViewIndexAtPosition", "(I)I")]);
        }
        (_, "getViewIndexAtPosition") => {
            locals.extend([I, PAYLOAD]);
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(3),
                call!(VIEW, "getStartOffset", "()I"),
                LocalGet(1),
                I32LeS,
                LocalGet(3),
                call!(VIEW, "getEndOffset", "()I"),
                LocalGet(1),
                I32GtS,
                I32And,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        (_, "layout") => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(2),
                LocalGet(1),
                LocalGet(0),
                call!(n, "getFlowAxis", "()I"),
                Select,
                store(class, slot(l, class, m, n, "layoutSpan", "I")?),
            ]);
            pool!();
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            strategy!();
            c.extend([
                LocalGet(0),
                call!(f::STRATEGY, "layout", f::LAYOUT),
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(tv::BOX_VIEW, "layout", "(II)V"),
            ]);
        }
        (_, "calculateMinorAxisRequirements") => {
            locals.push(F);
            let req = unjw_swing::api::size::SIZE;
            let ty = l.allocate(class, req)?;
            let ctor = l
                .construct(class, &method(req, "<init>", "()V"), ty, ty)?
                .context("flow span requirements")?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(2),
                Call(ctor),
                End,
                LocalGet(2),
                cast(ty),
            ]);
            pool!();
            c.extend([
                LocalGet(1),
                call!(VIEW, "getMinimumSpan", v::AXIS),
                LocalTee(3),
                I32TruncSatF32S,
                store(ty, slot(l, class, m, req, "minimum", "I")?),
                LocalGet(2),
                cast(ty),
                LocalGet(3),
            ]);
            pool!();
            c.extend([
                LocalGet(1),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                F32Max,
                I32TruncSatF32S,
                store(ty, slot(l, class, m, req, "preferred", "I")?),
                LocalGet(2),
                cast(ty),
                I32Const(i32::MAX),
                store(ty, slot(l, class, m, req, "maximum", "I")?),
                LocalGet(2),
                cast(ty),
                F32Const(0.5f32.into()),
                store(ty, slot(l, class, m, req, "alignment", "F")?),
                LocalGet(2),
            ]);
        }
        (_, "insertUpdate" | "removeUpdate" | "changedUpdate") => {
            pool!();
            c.extend([LocalGet(1), LocalGet(2), LocalGet(3), call!(VIEW, k, d)]);
            strategy!();
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(2),
                call!(SHAPE, "getBounds", BOUNDS),
                End,
                call!(f::STRATEGY, k, f::FLOW_UPDATE),
            ]);
        }
        _ => bail!("unknown FlowView {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
mod strategy;
mod ui;
