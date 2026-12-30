//! Standard headless image format as exposed by the JDK metadata API.
use super::*;
use crate::wasm::bytecode::Value;

fn text<T: Read + Seek>(s: &str, l: &mut Linker<T>) -> W<'static> {
    if s == "null" { NIL } else { lit(s, l) }
}
fn number(s: &str) -> W<'static> {
    W::I32Const(s.parse().expect("standard format integer"))
}
pub(super) fn emit<T: Read + Seek>(
    format: Class,
    class: u32,
    el: u32,
    val: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (root, resource, schema, key) = match format {
        Standard => (
            STD,
            "com.sun.imageio.plugins.common.StandardMetadataFormatResources",
            include_str!("standard.tsv"),
            "javax/imageio/metadata/IIOMetadataFormatImpl/standard",
        ),
        WbmpFormat => (
            "javax_imageio_wbmp_1.0",
            "com.sun.imageio.plugins.wbmp.WBMPMetadataFormatResources",
            include_str!("wbmp.tsv"),
            "javax/imageio/metadata/IIOMetadataFormatImpl/wbmp",
        ),
        _ => unreachable!(),
    };
    let ty = l.builtin_instance(B(format));
    let cache = l.builtin_global(key, Value::Ref(ty));
    c.extend([W::GlobalGet(cache), W::RefIsNull, W::If(E)]);
    create(class, MAP, 0, l, c)?;
    let find = call(MAP, "get", FIND, l)?;
    let put = call(MAP, "put", PUT, l)?;
    let add = call(LIST, "add", ADD, l)?;
    for row in schema.lines() {
        let data: Vec<_> = row.split('\t').collect();
        match data[..] {
            ["E", parent, name, policy, low, high, description] => {
                create(class, LIST, 1, l, c)?;
                create(class, MAP, 2, l, c)?;
                c.extend([
                    W::LocalGet(0),
                    lit(name, l),
                    number(policy),
                    number(low),
                    number(high),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    NIL,
                    text(description, l),
                    W::StructNew(el),
                    put.clone(),
                    W::Drop,
                ]);
                if !parent.is_empty() {
                    c.extend([
                        W::LocalGet(0),
                        lit(parent, l),
                        find.clone(),
                        cast(el),
                        W::StructGet {
                            struct_type_index: el,
                            field_index: 3,
                        },
                        lit(name, l),
                        add.clone(),
                        W::Drop,
                    ])
                }
            }
            [
                "A",
                parent,
                name,
                kind,
                dt,
                required,
                default,
                min,
                max,
                options,
                description,
            ] => {
                if kind == "16" {
                    create(class, LIST, 1, l, c)?;
                    for s in options.split('|') {
                        c.extend([W::LocalGet(1), lit(s, l), add.clone(), W::Drop])
                    }
                }
                c.extend([
                    W::LocalGet(0),
                    lit(parent, l),
                    find.clone(),
                    cast(el),
                    W::StructGet {
                        struct_type_index: el,
                        field_index: 4,
                    },
                    lit(name, l),
                    number(kind),
                    number(dt),
                    W::I32Const(i32::from(required == "true")),
                    text(default, l),
                ]);
                if kind == "32" {
                    c.extend([NIL, NIL, NIL, number(min), number(max)])
                } else {
                    c.extend([
                        text(min, l),
                        text(max, l),
                        if kind == "16" { W::LocalGet(1) } else { NIL },
                        W::I32Const(0),
                        W::I32Const(0),
                    ])
                }
                c.extend([
                    NIL,
                    text(description, l),
                    W::StructNew(val),
                    put.clone(),
                    W::Drop,
                ])
            }
            _ => unreachable!("invalid standard schema"),
        }
    }
    c.extend([
        lit(root, l),
        lit(resource, l),
        W::LocalGet(0),
        W::StructNew(ty),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
    ]);
    Ok(vec![R, R, R])
}
