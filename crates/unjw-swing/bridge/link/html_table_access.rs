//! Live HTML table and header contexts. Coordinates are resolved by the
//! Rust grid, while text, selection and element callbacks stay on the editor.
use super::*;
use unjw_swing::api::{
    attributes as at,
    editor_kit::{MIME, access as a},
    element_cursor, html, html_nodes, html_table_access as h, table_access as ax,
    text::{self, ELEMENT, TEXT_COMPONENT},
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let head = n == h::HEAD;
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![];
    let parent = l.classes.load(a::CHILD)?;
    macro_rules! vf {
        ($ty:expr,$key:expr,$sig:expr) => {
            l.virtual_call(
                class,
                &method($ty, $key, $sig),
                matches!($ty, ELEMENT | text::DOC),
            )?
            .0
        };
    }
    macro_rules! call {
        ($ty:expr,$key:expr,$sig:expr) => {
            Call(vf!($ty, $key, $sig))
        };
    }
    macro_rules! pane {
        () => {
            field(
                parent,
                read_slot(l, class, m, a::CHILD, "pane", a::OWNER)?,
                0,
                &mut c,
            )
        };
    }
    match k {
        "<init>" if head => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, n, "owner", h::OWNER)?),
        ]),
        "<init>" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            Call(
                l.construct(class, &method(a::CHILD, k, d), parent, class)?
                    .context("HTML table context")?,
            ),
        ]),
        "getAccessibleName"
        | "getAccessibleRole"
        | "getAccessibleDescription"
        | "getAccessibleIndexInParent" => c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(a::CHILD, k, d), false)?.0),
        ]),
        "getAccessibleTable" => c.push(LocalGet(0)),
        "query" => {
            field(
                parent,
                read_slot(l, class, m, a::CHILD, "element", element_cursor::NODE)?,
                0,
                &mut c,
            );
            let attr = l.classes.load(html::ATTRIBUTE)?;
            c.push(Call(l.initialize(attr)));
            for key in ["ROWSPAN", "COLSPAN"] {
                let idx = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: html::ATTRIBUTE.into(),
                            name: key.into(),
                            descriptor: html::ATTRIBUTE_TYPE.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.push(GlobalGet(idx));
            }
            c.extend([
                LocalGet(4),
                cast(l.classes.load("[I")?),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                RefFunc(vf!(ELEMENT, "getElementCount", "()I")),
                RefFunc(vf!(ELEMENT, "getElement", text::GET_LINE)),
                RefFunc(vf!(ELEMENT, "getName", MIME)),
                RefFunc(vf!("java/lang/String", "toCharArray", "()[C")),
                RefFunc(vf!(ELEMENT, "getAttributes", at::PARENT)),
                RefFunc(l.call(
                    class,
                    &method(html::HTML, "getIntegerAttributeValue", html::INTEGER),
                    false,
                )?),
                Call(l.import(Import::SwingHtmlGrid)),
            ]);
        }
        _ if k.starts_with("set") => {}
        "getAccessibleColumnDescription"
        | "getAccessibleRowDescription"
        | "getAccessibleSummary" => c.push(RefNull(NULL_REF)),
        "getAccessibleColumnHeader" if d == ax::GET_TABLE => c.push(RefNull(NULL_REF)),
        _ if !head
            && (matches!(k, "getAccessibleAt" if d==a::HIT_TEST)
                || k == "getAccessibleContext"
                || unjw_swing::api::html_component::handles(a::CHILD, k, d)) =>
        {
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(a::CHILD, k, d), false)?.0,
            ));
        }
        _ if head && !k.ends_with("ExtentAt") => {
            c.push(if k.starts_with("getSelected") {
                I32Const(0)
            } else if d.ends_with('I') || d.ends_with('Z') {
                I32Const(0)
            } else {
                RefNull(NULL_REF)
            });
            if k.starts_with("getSelected") {
                let arr = l.classes.load("[I")?;
                c.push(l.new_array(arr));
            }
        }
        "getSelectedAccessibleRows" | "getSelectedAccessibleColumns" => {
            locals.extend([ValType::I32, ValType::I32, ValType::I32, PAYLOAD, PAYLOAD]);
            let arr = l.classes.load("[I")?;
            let (count, selected) = if k.ends_with("Rows") {
                ("getAccessibleRowCount", "isAccessibleRowSelected")
            } else {
                ("getAccessibleColumnCount", "isAccessibleColumnSelected")
            };
            c.extend([
                LocalGet(0),
                call!(n, count, "()I"),
                LocalTee(1),
                l.new_array(arr),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(1),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(n, selected, "(I)Z"),
                If(E),
                LocalGet(4),
                cast(arr),
                LocalGet(3),
                LocalGet(2),
                ArraySet(arr),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(3),
                l.new_array(arr),
                LocalTee(5),
                cast(arr),
                I32Const(0),
                LocalGet(4),
                cast(arr),
                I32Const(0),
                LocalGet(3),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
                LocalGet(5),
            ]);
        }
        _ => {
            if head {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(n, "headerExtent", "(II)I"),
                    LocalTee(6),
                    I32Const(0),
                    I32GeS,
                    If(E),
                    LocalGet(6),
                    Return,
                    End,
                ]);
            }
            let arr = l.classes.load("[I")?;
            let info = 1 + l.signature(d)?.params.len() as u32;
            let elem = info + 1;
            let tmp = info + 2;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            c.extend([I32Const(7), l.new_array(arr), LocalSet(info)]);
            macro_rules! data {
                ($idx:expr) => {
                    c.extend([LocalGet(info), cast(arr), I32Const($idx), ArrayGet(arr)])
                };
            }
            macro_rules! query {
                ($r:expr,$col:expr,$mode:expr) => {{
                    if head {
                        field(
                            class,
                            read_slot(l, class, m, n, "owner", h::OWNER)?,
                            0,
                            &mut c,
                        );
                    } else {
                        c.push(LocalGet(0));
                    }
                    c.extend([
                        $r,
                        $col,
                        I32Const($mode),
                        LocalGet(info),
                        call!(h::TABLE, "query", h::QUERY),
                        LocalSet(elem),
                    ]);
                }};
            }
            let pair = d.starts_with("(II");
            let row = if pair
                || matches!(k, "isAccessibleRowSelected" | "getAccessibleRowHeader")
                    && d.starts_with("(I")
            {
                LocalGet(1)
            } else {
                I32Const(0)
            };
            let col = if pair {
                LocalGet(2)
            } else if matches!(
                k,
                "isAccessibleColumnSelected" | "getAccessibleColumnHeader"
            ) && d.starts_with("(I")
            {
                LocalGet(1)
            } else {
                I32Const(0)
            };
            let mode = if head {
                1
            } else if k == "getAccessibleCaption" {
                2
            } else if k == "getAccessibleAt" {
                3
            } else {
                0
            };
            query!(row, col, mode);
            match k {
                "getAccessibleRowCount" => data!(0),
                "getAccessibleColumnCount" => data!(1),
                "getAccessibleRowExtentAt" => data!(2),
                "getAccessibleColumnExtentAt" => data!(3),
                "getAccessibleChildrenCount" => {
                    data!(0);
                    data!(1);
                    c.push(I32Mul);
                }
                "getAccessibleRow" | "getAccessibleColumn" | "getAccessibleChild" => {
                    c.push(LocalGet(1));
                    data!(0);
                    data!(1);
                    c.extend([
                        I32Mul,
                        I32GeS,
                        LocalGet(1),
                        I32Const(0),
                        I32LtS,
                        I32Or,
                        If(E),
                        if k == "getAccessibleChild" {
                            RefNull(NULL_REF)
                        } else {
                            I32Const(-1)
                        },
                        Return,
                        End,
                    ]);
                    if k == "getAccessibleChild" {
                        c.extend([LocalGet(0), LocalGet(1)]);
                        data!(0);
                        c.extend([I32DivS, LocalGet(1)]);
                        data!(1);
                        c.extend([I32RemS, call!(n, "getAccessibleAt", ax::AT)]);
                    } else {
                        c.push(LocalGet(1));
                        data!(1);
                        c.push(if k == "getAccessibleRow" {
                            I32DivS
                        } else {
                            I32RemS
                        });
                    }
                }
                "getAccessibleIndex" => {
                    c.push(LocalGet(1));
                    data!(0);
                    c.extend([I32GeS, LocalGet(2)]);
                    data!(1);
                    c.extend([I32GeS, I32Or, If(E), I32Const(-1), Return, End, LocalGet(1)]);
                    data!(1);
                    c.extend([I32Mul, LocalGet(2), I32Add]);
                }
                "getAccessibleRowHeader" if d == ax::GET_TABLE => {
                    let cache = slot(
                        l,
                        class,
                        m,
                        n,
                        "rowHeadersTable",
                        unjw_swing::api::html_info::HEAD,
                    )?;
                    field(class, cache, 0, &mut c);
                    c.extend([
                        LocalTee(tmp),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(tmp),
                        Return,
                        End,
                    ]);
                    data!(4);
                    let id = l.allocate(class, h::HEAD)?;
                    c.extend([
                        If(BlockType::Result(PAYLOAD)),
                        l.new_object(id),
                        LocalTee(tmp),
                        LocalGet(0),
                        Call(
                            l.construct(class, &method(h::HEAD, "<init>", h::INIT_HEAD), id, id)?
                                .context("header context")?,
                        ),
                        LocalGet(0),
                        cast(class),
                        LocalGet(tmp),
                        store(class, cache),
                        LocalGet(tmp),
                        Else,
                        RefNull(NULL_REF),
                        End,
                    ]);
                }
                "getAccessibleRowHeader" | "getAccessibleColumnHeader" => {
                    data!(5);
                    c.extend([I32Eqz, If(E), RefNull(NULL_REF), Return, End]);
                    pane!();
                    c.extend([
                        call!(TEXT_COMPONENT, "getDocument", text::GET_DOC),
                        LocalGet(elem),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        LocalTee(tmp + 1),
                        LocalGet(elem),
                        call!(ELEMENT, "getEndOffset", "()I"),
                        LocalGet(tmp + 1),
                        I32Sub,
                        call!(text::DOC, "getText", text::READ),
                    ]);
                }
                "getAccessibleAt" | "getAccessibleCaption" => {
                    c.extend([
                        LocalGet(elem),
                        RefIsNull,
                        If(E),
                        RefNull(NULL_REF),
                        Return,
                        End,
                    ]);
                    for (i, ty) in [html_nodes::TEXT, html_nodes::ICON, h::TABLE]
                        .into_iter()
                        .enumerate()
                    {
                        data!(6);
                        let id = l.allocate(class, ty)?;
                        c.extend([
                            I32Const(i as i32),
                            I32Eq,
                            If(E),
                            l.new_object(id),
                            LocalTee(tmp),
                        ]);
                        pane!();
                        c.extend([
                            LocalGet(elem),
                            I32Const(0),
                            Call(
                                l.construct(class, &method(ty, "<init>", a::CHILD_INIT), id, id)?
                                    .context("accessible cell content")?,
                            ),
                            LocalGet(tmp),
                            Return,
                            End,
                        ]);
                    }
                    c.push(RefNull(NULL_REF));
                }
                "isAccessibleSelected"
                | "isAccessibleRowSelected"
                | "isAccessibleColumnSelected" => {
                    c.extend([
                        LocalGet(elem),
                        RefIsNull,
                        If(E),
                        I32Const(0),
                        Return,
                        End,
                        LocalGet(elem),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        LocalSet(tmp + 1),
                    ]);
                    if !pair {
                        let row = k == "isAccessibleRowSelected";
                        data!(if row { 1 } else { 0 });
                        c.extend([I32Const(1), I32Sub, LocalSet(tmp + 2)]);
                        query!(
                            LocalGet(if row { 1 } else { tmp + 2 }),
                            LocalGet(if row { tmp + 2 } else { 1 }),
                            0
                        );
                        c.extend([LocalGet(elem), RefIsNull, If(E), I32Const(0), Return, End]);
                    }
                    c.push(LocalGet(tmp + 1));
                    pane!();
                    c.extend([
                        call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                        I32GeS,
                        LocalGet(elem),
                        call!(ELEMENT, "getEndOffset", "()I"),
                    ]);
                    pane!();
                    c.extend([
                        call!(TEXT_COMPONENT, "getSelectionEnd", "()I"),
                        I32LeS,
                        I32And,
                    ]);
                }
                _ => bail!("unknown HTML table operation {m:?}"),
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
