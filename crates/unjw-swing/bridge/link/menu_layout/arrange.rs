use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let output = 1;
    let mut locals = vec![PAYLOAD; 7];
    if k != "layoutMenuItem" {
        locals.pop();
    }
    let (data, alignment, size, rect, icon, text) = (2, 3, 4, 5, 6, 7);
    let arr = l.classes.load("[I")?;
    let rt = l.classes.load(RECT)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, H, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! size {
        ($name:expr) => {{
            get!(&format!("{}Size", u::property($name)), u::SIZE_REF);
            c.push(LocalSet(size));
        }};
    }
    macro_rules! rect {
        ($name:expr) => {
            c.extend([
                LocalGet(output),
                call!(
                    RESULT,
                    &format!("get{}Rect", $name),
                    "()Ljava/awt/Rectangle;"
                ),
            ])
        };
    }
    macro_rules! new {
        ($o:expr,$id:expr) => {{
            let ty = l.allocate(class, $o)?;
            let ctor = l
                .construct(class, &method($o, "<init>", "()V"), ty, ty)?
                .context("menu layout result")?;
            c.extend([l.new_object(ty), LocalTee($id), Call(ctor)]);
        }};
    }
    macro_rules! arg {
        ($i:expr,$v:expr) => {{
            c.extend([LocalGet(data), cast(arr), I32Const($i)]);
            $v;
            c.push(ArraySet(arr));
        }};
    }
    match k {
        "prepareForLayout" => {
            for key in ["Check", "Acc", "Arrow"] {
                size!(key);
                rect!(key);
                c.extend([
                    cast(rt),
                    LocalGet(size),
                    call!(SIZE, "getMaxWidth", "()I"),
                    store(rt, slot(l, class, m, RECT, "width", "I")?),
                ]);
            }
        }
        "layoutIconAndTextInLabelRect" => {
            for (key, id) in [("Icon", icon), ("Text", text)] {
                new!(RECT, id);
                c.extend([
                    LocalGet(output),
                    LocalGet(id),
                    call!(RESULT, &format!("set{key}Rect"), "(Ljava/awt/Rectangle;)V"),
                ]);
            }
            rect!("Label");
            c.push(LocalSet(rect));
            super::measure::compound(l, class, m, &mut c, rect, icon, text)?;
        }
        _ => {
            new!(RESULT, output);
            for name in u::NAMES {
                size!(name);
                rect!(name);
                c.extend([
                    LocalGet(size),
                    call!(SIZE, "getWidth", "()I"),
                    LocalGet(size),
                    call!(SIZE, "getHeight", "()I"),
                    call!(RECT, "setSize", "(II)V"),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(output),
                call!(H, "prepareForLayout", u::RESULT_ARG),
                LocalGet(0),
                call!(H, "isLeftToRight", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(H, "getLTRColumnAlignment", u::COLUMNS),
                Else,
                LocalGet(0),
                call!(H, "getRTLColumnAlignment", u::COLUMNS),
                End,
                LocalSet(alignment),
                I32Const(unjw_swing::menu_layout::LEN as i32),
                l.new_array(arr),
                LocalSet(data),
            ]);
            for (i, name) in u::NAMES.into_iter().enumerate() {
                size!(name);
                rect!(name);
                c.push(LocalSet(rect));
                for (j, axis) in u::DIMS.into_iter().enumerate() {
                    let idx = (i * 4 + j) as i32;
                    if j < 2 {
                        arg!(
                            idx,
                            field(
                                rt,
                                read_slot(l, class, m, RECT, &u::property(axis), "I")?,
                                rect,
                                &mut c
                            )
                        );
                    } else {
                        arg!(
                            idx,
                            c.extend([LocalGet(size), call!(SIZE, &format!("get{axis}"), "()I")])
                        );
                    }
                }
                if i != 5 {
                    arg!(
                        37 + i as i32,
                        c.extend([
                            LocalGet(alignment),
                            call!(ALIGN, &format!("get{name}Alignment"), "()I")
                        ])
                    );
                }
            }
            get!("viewRect", u::RECT);
            c.push(LocalSet(rect));
            for (i, axis) in ["x", "y", "width", "height"].into_iter().enumerate() {
                arg!(
                    24 + i as i32,
                    field(rt, read_slot(l, class, m, RECT, axis, "I")?, rect, &mut c)
                );
            }
            for (i, source) in [20, 21, 22, 23, 16, 13, 11, 14, 12].into_iter().enumerate() {
                let (name, d) = u::PARAMS[source];
                arg!(28 + i as i32, get!(&u::property(name), d));
            }
            c.extend([
                LocalGet(data),
                cast(arr),
                Call(l.import(Import::SwingMenuLayout)),
            ]);
            for (i, name) in u::NAMES.into_iter().enumerate() {
                rect!(name);
                for axis in 0..4 {
                    c.extend([
                        LocalGet(data),
                        cast(arr),
                        I32Const(i as i32 * 4 + axis),
                        ArrayGet(arr),
                    ]);
                }
                c.push(call!(RECT, "setBounds", "(IIII)V"));
            }
            get!("columnLayout", "Z");
            c.extend([
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(output),
                call!(H, "layoutIconAndTextInLabelRect", u::RESULT_ARG),
                End,
                LocalGet(output),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
