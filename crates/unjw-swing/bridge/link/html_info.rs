//! Element-info constructors retain the owning HTML document and lazily
//! allocate the same context for repeated accessibility queries.
use super::*;
use unjw_swing::api::{
    attributes as at, defaults, editor_kit::access as a, element_cursor, html, html_component as h,
    html_info as i, html_nodes, html_table_access as table, icon, text,
};
const HASH: &str = "java/util/HashMap";
const LIST: &str = "java/util/ArrayList";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $sig), $t == text::ELEMENT)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($t:expr,$key:expr,$sig:expr,$idx:expr) => {{
            let id = l.classes.load($t)?;
            field(id, read_slot(l, class, m, $t, $key, $sig)?, $idx, &mut c)
        }};
    }
    macro_rules! put {
        ($key:expr,$sig:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $sig)?),
            ])
        };
    }
    macro_rules! new{($ty:expr,$idx:expr,$sig:expr $(,$arg:expr)*)=>{{
        let id=l.allocate(class,$ty)?;
        let init=l.construct(class,&method($ty,"<init>",$sig),id,id)?.context("accessible HTML info")?;
        c.extend([l.new_object(id),LocalTee($idx),$($arg,)*Call(init)]);
    }}}
    match k {
        "<init>" if i::binding(n) => {
            let parent = l.classes.load(h::INFO)?;
            c.push(LocalGet(0));
            if n == i::CELL {
                get!(h::INFO, "access", i::ACCESS, 1);
            } else {
                c.push(LocalGet(1));
            }
            c.extend([
                LocalGet(2),
                LocalGet(3),
                Call(
                    l.construct(class, &method(h::INFO, k, h::PARENT), parent, class)?
                        .context("element info")?,
                ),
            ]);
            if n == i::CELL {
                put!("header", "Z", LocalGet(4));
            }
        }
        "<init>" => {
            let parent = l.classes.load(a::CHILD)?;
            c.push(LocalGet(0));
            get!(h::INFO, "access", i::ACCESS, 1);
            c.extend([
                LocalGet(2),
                Call(
                    l.construct(class, &method(a::CHILD, k, h::INIT), parent, class)?
                        .context("accessible context")?,
                ),
            ]);
        }
        "getAccessibleContext" => {
            locals.push(PAYLOAD);
            let ty = match n {
                i::TEXT => html_nodes::TEXT,
                i::ICON => html_nodes::ICON,
                _ => table::TABLE,
            };
            get!(n, "context", icon::CONTEXT, 0);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            new!(ty, 1, &i::init(n), LocalGet(0), LocalGet(0));
            put!("context", icon::CONTEXT, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        "isHeaderCell" => get!(n, "header", "Z", 0),
        "getRowCount" | "getColumnCount" => {
            get!(h::INFO, "element", element_cursor::NODE, 0);
            let attr = l.classes.load(html::ATTRIBUTE)?;
            let key = if k == "getRowCount" {
                "ROWSPAN"
            } else {
                "COLSPAN"
            };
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
            c.extend([
                call!(text::ELEMENT, "getAttributes", at::PARENT),
                Call(l.initialize(attr)),
                GlobalGet(idx),
                I32Const(1),
                Call(l.call(
                    class,
                    &method(html::HTML, "getIntegerAttributeValue", html::INTEGER),
                    false,
                )?),
            ]);
        }
        "addRowHeader" => {
            locals.push(PAYLOAD);
            get!(n, "rowHeadersTable", i::HEAD, 0);
            c.extend([LocalTee(3), RefIsNull, If(E)]);
            new!(table::HEAD, 3, table::INIT_HEAD, LocalGet(0));
            put!("rowHeadersTable", i::HEAD, LocalGet(3));
            c.extend([
                End,
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                call!(table::HEAD, "addHeader", d),
            ]);
        }
        "addHeader" | "headerExtent" => {
            let add = k == "addHeader";
            locals.extend([PAYLOAD; 3]);
            get!(n, "cells", i::CELLS, 0);
            c.extend([LocalTee(3), RefIsNull, If(E)]);
            if add {
                new!(HASH, 3, "()V");
                put!("cells", i::CELLS, LocalGet(3));
            } else {
                c.extend([I32Const(-1), Return]);
            }
            c.extend([
                End,
                LocalGet(3),
                LocalGet(if add { 2 } else { 1 }),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                    false,
                )?),
                LocalTee(4),
                call!(HASH, "get", defaults::GET),
                LocalTee(5),
                RefIsNull,
                If(E),
            ]);
            if add {
                new!(LIST, 5, "()V");
                c.extend([
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    call!(HASH, "put", defaults::PUT),
                    Drop,
                    End,
                    LocalGet(5),
                    LocalGet(1),
                    call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                ]);
            } else {
                c.extend([
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(5),
                    LocalGet(2),
                    call!(LIST, "get", "(I)Ljava/lang/Object;"),
                    call!(i::CELL, "getRowCount", "()I"),
                ]);
            }
        }
        _ => bail!("unknown HTML info operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
