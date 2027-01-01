//! Track presses, drag clamping, repeated scrolling and release.
use super::*;
const MOUSE: &str = "java/awt/event/MouseEvent";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![PAYLOAD; 4];
    locals.extend([I; 8]);
    let (owner, slider, thumb, track, vertical, invert, at, start, length, pos, low, high) =
        (2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    let ui = l.classes.load(UI)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr) => {
            field(
                class,
                read_slot(l, class, m, u::TRACK, $key, "I")?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($key:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, u::TRACK, $key, "I")?),
            ])
        };
    }
    macro_rules! ui {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, owner, &mut c)
        };
    }
    macro_rules! drag {
        ($i:expr) => {
            c.extend([
                LocalGet(owner),
                cast(ui),
                I32Const($i),
                store(ui, slot(l, class, m, UI, "isDragging", "Z")?),
            ])
        };
    }
    macro_rules! rect {
        ($i:expr,$key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! axis {
        ($i:expr,$x:expr,$y:expr) => {{
            rect!($i, $y);
            rect!($i, $x);
            c.extend([LocalGet(vertical), Select]);
        }};
    }
    macro_rules! left {
        () => {
            c.extend([
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        unjw_swing::api::UTILITIES,
                        "isLeftMouseButton",
                        "(Ljava/awt/event/MouseEvent;)Z",
                    ),
                    false,
                )?),
            ])
        };
    }
    macro_rules! adjust {
        ($i:expr) => {
            c.extend([
                LocalGet(slider),
                I32Const($i),
                call!(S, "setValueIsAdjusting", "(Z)V"),
            ])
        };
    }
    if k == "mouseMoved" {
        c.push(End);
        return Ok(Body::new(vec![], c));
    }
    field(
        class,
        read_slot(l, class, m, u::TRACK, "owner", u::OWNER)?,
        0,
        &mut c,
    );
    c.push(LocalSet(owner));
    ui!("slider", u::SLIDER);
    c.push(LocalSet(slider));
    if k != "shouldScroll" {
        c.extend([
            LocalGet(slider),
            call!(AWT, "isEnabled", "()Z"),
            I32Eqz,
            If(E),
            Return,
            End,
        ]);
    }
    if k == "mouseReleased" {
        put!("offset", I32Const(0));
        ui!("scrollTimer", u::TIMER);
        c.push(call!(TIMER, "stop", "()V"));
        drag!(0);
        adjust!(0);
        c.extend([LocalGet(slider), call!(AWT, "repaint", "()V"), End]);
        return Ok(Body::new(locals, c));
    }
    if k == "mousePressed" {
        c.extend([LocalGet(owner), call!(UI, "calculateGeometry", "()V")]);
    }
    if k != "shouldScroll" {
        for (key, op) in [("currentMouseX", "getX"), ("currentMouseY", "getY")] {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(MOUSE, op, "()I"),
                store(class, slot(l, class, m, u::TRACK, key, "I")?),
            ]);
        }
    }
    ui!("thumbRect", u::RECT);
    c.extend([
        LocalSet(thumb),
        LocalGet(slider),
        call!(S, "getOrientation", "()I"),
        LocalSet(vertical),
        LocalGet(owner),
        call!(UI, "drawInverted", "()Z"),
        LocalGet(vertical),
        I32Xor,
        LocalSet(invert),
    ]);
    get!("currentMouseY");
    get!("currentMouseX");
    c.extend([LocalGet(vertical), Select, LocalSet(at)]);
    axis!(thumb, "x", "y");
    c.push(LocalSet(start));
    axis!(thumb, "width", "height");
    c.push(LocalSet(length));
    match k {
        "shouldScroll" => {
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32GtS,
                LocalGet(invert),
                I32Xor,
                If(BlockType::Result(I)),
                LocalGet(start),
                LocalGet(length),
                I32Add,
                LocalGet(at),
                I32LtS,
                Else,
                LocalGet(start),
                LocalGet(at),
                I32GtS,
                End,
                LocalGet(1),
                I32Const(0),
                I32GtS,
                If(BlockType::Result(I)),
                LocalGet(slider),
                call!(S, "getValue", "()I"),
                LocalGet(slider),
                call!(S, "getExtent", "()I"),
                I32Add,
                LocalGet(slider),
                call!(S, "getMaximum", "()I"),
                I32LtS,
                Else,
                LocalGet(slider),
                call!(S, "getValue", "()I"),
                LocalGet(slider),
                call!(S, "getMinimum", "()I"),
                I32GtS,
                End,
                I32And,
            ]);
        }
        "mousePressed" => {
            c.extend([
                LocalGet(slider),
                call!(JC, "isRequestFocusEnabled", "()Z"),
                If(E),
                LocalGet(slider),
                call!(AWT, "requestFocus", "()V"),
                End,
                LocalGet(thumb),
            ]);
            get!("currentMouseX");
            get!("currentMouseY");
            c.extend([
                call!(RECT, "contains", "(II)Z"),
                If(E),
                lit(l, "Slider.onlyLeftMouseButtonDrag"),
                Call(l.call(
                    class,
                    &method(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    false,
                )?),
            ]);
            left!();
            c.extend([
                I32Eqz,
                I32And,
                If(E),
                Return,
                End,
                LocalGet(at),
                LocalGet(start),
                I32Sub,
                LocalSet(pos),
            ]);
            put!("offset", LocalGet(pos));
            drag!(1);
            c.extend([Return, End]);
            left!();
            c.extend([I32Eqz, If(E), Return, End]);
            drag!(0);
            adjust!(1);
            c.extend([
                LocalGet(thumb),
                call!(RECT, "isEmpty", "()Z"),
                If(E),
                LocalGet(slider),
                call!(AWT, "getHeight", "()I"),
                LocalGet(slider),
                call!(AWT, "getWidth", "()I"),
                LocalGet(vertical),
                Select,
                I32Const(2),
                I32DivS,
                LocalSet(start),
                End,
                I32Const(1),
                I32Const(-1),
                LocalGet(at),
                LocalGet(start),
                I32GeS,
                LocalGet(invert),
                I32Xor,
                Select,
                LocalSet(pos),
                LocalGet(0),
                LocalGet(pos),
                call!(u::TRACK, "shouldScroll", "(I)Z"),
                If(E),
                LocalGet(owner),
                LocalGet(pos),
                call!(UI, "scrollDueToClickInTrack", "(I)V"),
                End,
                LocalGet(0),
                LocalGet(pos),
                call!(u::TRACK, "shouldScroll", "(I)Z"),
                If(E),
            ]);
            ui!("scrollTimer", u::TIMER);
            c.push(call!(TIMER, "stop", "()V"));
            ui!("scrollListener", u::SCROLL_REF);
            c.extend([LocalGet(pos), call!(u::SCROLL, "setDirection", "(I)V")]);
            ui!("scrollTimer", u::TIMER);
            c.extend([call!(TIMER, "start", "()V"), End]);
        }
        "mouseDragged" => {
            ui!("isDragging", "Z");
            c.extend([I32Eqz, If(E), Return, End]);
            adjust!(1);
            ui!("trackRect", u::RECT);
            c.push(LocalSet(track));
            axis!(track, "x", "y");
            c.push(LocalTee(low));
            axis!(track, "width", "height");
            c.extend([
                I32Add,
                I32Const(1),
                I32Sub,
                LocalSet(high),
                LocalGet(slider),
                call!(S, "getMaximum", "()I"),
                LocalGet(slider),
                call!(S, "getExtent", "()I"),
                I32Sub,
                LocalSet(pos),
                LocalGet(vertical),
                If(BlockType::Result(I)),
                LocalGet(owner),
                LocalGet(pos),
                call!(UI, "yPositionForValue", "(I)I"),
                Else,
                LocalGet(owner),
                LocalGet(pos),
                call!(UI, "xPositionForValue", "(I)I"),
                End,
                LocalSet(pos),
                LocalGet(invert),
                If(E),
                LocalGet(pos),
                LocalSet(low),
                Else,
                LocalGet(pos),
                LocalSet(high),
                End,
                LocalGet(length),
                I32Const(2),
                I32DivS,
                LocalSet(length),
                LocalGet(at),
            ]);
            get!("offset");
            c.extend([
                I32Sub,
                LocalGet(length),
                I32Add,
                LocalTee(pos),
                LocalGet(low),
                I32LtS,
                If(E),
                LocalGet(low),
                LocalSet(pos),
                End,
                LocalGet(pos),
                LocalGet(high),
                I32GtS,
                If(E),
                LocalGet(high),
                LocalSet(pos),
                End,
                LocalGet(pos),
                LocalGet(length),
                I32Sub,
                LocalSet(start),
                LocalGet(vertical),
                If(E),
                LocalGet(owner),
            ]);
            rect!(thumb, "x");
            c.extend([
                LocalGet(start),
                call!(UI, "setThumbLocation", "(II)V"),
                LocalGet(slider),
                LocalGet(owner),
                LocalGet(pos),
                call!(UI, "valueForYPosition", "(I)I"),
                call!(S, "setValue", "(I)V"),
                Else,
                LocalGet(owner),
                LocalGet(start),
            ]);
            rect!(thumb, "y");
            c.extend([
                call!(UI, "setThumbLocation", "(II)V"),
                LocalGet(slider),
                LocalGet(owner),
                LocalGet(pos),
                call!(UI, "valueForXPosition", "(I)I"),
                call!(S, "setValue", "(I)V"),
                End,
            ]);
        }
        _ => bail!("Unexpected slider track method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
