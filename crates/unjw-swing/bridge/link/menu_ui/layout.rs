//! The layout helper owns the shared widths for both measurement and painting.
use super::*;
use ml::HELPER as H;
use unjw_swing::api::{menu_layout as ml, painting as drawing};
const G: &str = "java/awt/Graphics";
const RECT: &str = "java/awt/Rectangle";
const INS: &str = "java/awt/Insets";
const SET_FONT: &str = "(Ljava/awt/Font;)V";
const GET_FONT: &str = "()Ljava/awt/Font;";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
const COMPONENTS: [&str; 4] = ["Check", "Label", "Acc", "Arrow"];
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let paint = m.name == "paintMenuItem";
    let (item, check, arrow, gap, start) = if paint {
        (2, 3, 4, 7, 8)
    } else {
        (1, 2, 3, 4, 5)
    };
    let [
        helper,
        view,
        result,
        old_font,
        old_color,
        temp,
        text,
        insets,
        height,
        w,
        h,
    ] = std::array::from_fn::<_, 11, _>(|i| start + i as u32);
    let mut locals = vec![PAYLOAD; 8];
    locals.extend([I; 3]);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, BASE, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($t:expr,$idx:expr,$key:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $key, "I")?,
                $idx,
                &mut c,
            )
        };
    }
    macro_rules! init {
        ($o:expr,$i:expr,$d:expr) => {{
            let ty = l.allocate(class, $o)?;
            let init = l
                .construct(class, &method($o, "<init>", $d), ty, ty)?
                .context("menu layout constructor")?;
            c.extend([Call(l.initialize(ty)), l.new_object(ty), LocalTee($i)]);
            Call(init)
        }};
    }
    let helper_type = l.classes.load(H)?;
    c.push(Call(l.initialize(helper_type)));
    if paint {
        c.extend([
            LocalGet(1),
            call!(G, "getFont", GET_FONT),
            LocalSet(old_font),
            LocalGet(1),
            call!(G, "getColor", "()Ljava/awt/Color;"),
            LocalSet(old_color),
            LocalGet(1),
            LocalGet(item),
            call!(AWT, "getFont", GET_FONT),
            call!(G, "setFont", SET_FONT),
        ]);
        let init = init!(RECT, view, "(IIII)V");
        c.extend([
            I32Const(0),
            I32Const(0),
            LocalGet(item),
            call!(AWT, "getWidth", "()I"),
            LocalGet(item),
            call!(AWT, "getHeight", "()I"),
            init,
            LocalGet(view),
            LocalGet(item),
            call!(JC, "getInsets", "()Ljava/awt/Insets;"),
            stat!(
                drawing::PAINT,
                "applyInsets",
                "(Ljava/awt/Rectangle;Ljava/awt/Insets;)V"
            ),
        ]);
    } else {
        c.extend([
            stat!(H, "createMaxRect", "()Ljava/awt/Rectangle;"),
            LocalSet(view),
        ]);
    }
    let init = init!(H, helper, ml::ROW);
    c.extend([
        LocalGet(item),
        LocalGet(check),
        LocalGet(arrow),
        LocalGet(view),
        LocalGet(gap),
    ]);
    get!("acceleratorDelimiter", ui::STR);
    c.extend([
        LocalGet(item),
        call!(
            AWT,
            "getComponentOrientation",
            "()Ljava/awt/ComponentOrientation;"
        ),
        call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
        LocalGet(item),
        call!(AWT, "getFont", GET_FONT),
    ]);
    get!("acceleratorFont", ui::FONT);
    get!("menuItem", ui::ITEM);
    c.extend([
        stat!(H, "useCheckAndArrow", ml::USE),
        LocalGet(0),
        call!(BASE, "getPropertyPrefix", button::PREFIX),
        init,
    ]);
    if paint {
        c.extend([
            LocalGet(helper),
            call!(H, "layoutMenuItem", ml::RESULT_GET),
            LocalSet(result),
            LocalGet(0),
            LocalGet(1),
            LocalGet(item),
            LocalGet(5),
            call!(BASE, "paintBackground", ui::BACK),
        ]);
        for (name, colors) in [
            ("paintCheckIcon", 2),
            ("paintIcon", 1),
            ("paintAccText", 3),
            ("paintArrowIcon", 1),
        ] {
            if name == "paintAccText" {
                c.extend([
                    LocalGet(helper),
                    call!(H, "getText", button::PREFIX),
                    LocalTee(text),
                    call!(STR, "isEmpty", "()Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(result),
                    call!(ml::RESULT, "getTextRect", "()Ljava/awt/Rectangle;"),
                    LocalSet(view),
                ]);
                caption::paint(l, class, &mut c, item, view, temp)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(item),
                    LocalGet(view),
                    LocalGet(text),
                    call!(BASE, "paintText", ui::TEXT),
                    End,
                    End,
                ]);
            }
            c.extend([LocalGet(1), LocalGet(helper), LocalGet(result)]);
            match name {
                "paintCheckIcon" => c.extend([LocalGet(old_color), LocalGet(6)]),
                "paintIcon" => c.push(LocalGet(old_color)),
                "paintArrowIcon" => c.push(LocalGet(6)),
                _ => {
                    for key in [
                        "disabledForeground",
                        "acceleratorSelectionForeground",
                        "acceleratorForeground",
                    ] {
                        get!(key, ui::COLOR);
                    }
                }
            }
            c.push(stat!(drawing::PAINT,name,&format!("(Ljava/awt/Graphics;Ljavax/swing/internal/MenuItemLayoutHelper;Ljavax/swing/internal/MenuItemLayoutHelper$LayoutResult;{})V","Ljava/awt/Color;".repeat(colors))));
        }
        c.extend([
            LocalGet(1),
            LocalGet(old_color),
            call!(G, "setColor", SET_COLOR),
            LocalGet(1),
            LocalGet(old_font),
            call!(G, "setFont", SET_FONT),
        ]);
    } else {
        let dim = l.classes.load(DIM)?;
        let init = init!(DIM, result, "(II)V");
        c.extend([
            LocalGet(helper),
            call!(H, "getLeadingGap", "()I"),
            I32Const(0),
            init,
        ]);
        for key in COMPONENTS {
            c.extend([
                LocalGet(helper),
                call!(H, &format!("get{key}Size"), &format!("(){}", ml::SIZE_REF)),
                LocalTee(temp),
                LocalGet(helper),
                call!(
                    H,
                    if key == "Check" {
                        "getAfterCheckIconGap"
                    } else {
                        "getGap"
                    },
                    "()I"
                ),
                LocalGet(result),
                stat!(H, "addMaxWidth", ml::ADD_MAX),
                LocalGet(temp),
                call!(ml::SIZE, "getHeight", "()I"),
                LocalGet(height),
                stat!("java/lang/Math", "max", "(II)I"),
                LocalSet(height),
            ]);
            if key == "Check" {
                c.extend([
                    LocalGet(helper),
                    call!(H, "isTopLevelMenu", "()Z"),
                    I32Eqz,
                    LocalGet(helper),
                    call!(H, "getMinTextOffset", "()I"),
                    LocalTee(w),
                    I32Const(0),
                    I32GtS,
                    I32And,
                    If(E),
                    LocalGet(result),
                    cast(dim),
                    LocalGet(w),
                ]);
                read!(DIM, result, "width");
                c.extend([
                    stat!("java/lang/Math", "max", "(II)I"),
                    store(dim, slot(l, class, m, DIM, "width", "I")?),
                    End,
                ]);
            }
        }
        read!(DIM, result, "width");
        c.extend([
            LocalSet(w),
            LocalGet(height),
            LocalSet(h),
            LocalGet(item),
            call!(JC, "getInsets", "()Ljava/awt/Insets;"),
            LocalTee(insets),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        for (axis, x, y) in [(w, "left", "right"), (h, "top", "bottom")] {
            c.push(LocalGet(axis));
            read!(INS, insets, x);
            read!(INS, insets, y);
            c.extend([I32Add, I32Add, LocalSet(axis)]);
        }
        c.extend([
            End,
            LocalGet(result),
            LocalGet(w),
            I32Const(1),
            I32Or,
            LocalGet(h),
            LocalGet(0),
            call!(BASE, "getPropertyPrefix", button::PREFIX),
            Call(
                l.string_literal(&".evenHeight".encode_utf16().collect::<Vec<_>>())
                    .1,
            ),
            call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
            I32Eqz,
            I32Or,
            call!(DIM, "setSize", "(II)V"),
            LocalGet(result),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
