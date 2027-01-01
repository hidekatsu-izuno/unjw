//! Tag and Attribute objects are singletons in the guest heap. The three
//! synthetic tag objects have fields, but are absent from the public lookup.
use super::*;
use unjw_swing::{
    api::{
        attributes::{ATTR, GET, STYLE, VALUE},
        html::{
            ATTRIBUTE, ATTRIBUTE_ARRAY, ATTRIBUTE_TYPE, HTML, INIT, MAP_TYPE, TAG, TAG_ARRAY,
            TAG_INIT, TAG_TYPE, UNKNOWN, keys, label, names,
        },
    },
    text::html::Tag,
};
const MAP: &str = "java/util/Hashtable";
const STR: &str = "java/lang/String";
const TEXT: &str = "Ljava/lang/String;";
const READ: &str = "()Ljava/lang/String;";
const E: BlockType = BlockType::Empty;

fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$key:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $key, $d), $o == ATTR)?.0)
        };
    }
    macro_rules! global {
        ($o:expr,$key:expr,$d:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: $o.into(),
                    name: $key.into(),
                    descriptor: $d.into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    if k != "<clinit>" && (n != HTML || k == "<init>") {
        nonnull(0, l, &mut c);
    }
    match (n, k) {
        (HTML, "<init>") => {}
        (HTML, "getAllTags" | "getAllAttributeKeys" | "getTag" | "getAttributeKey") => {
            let (ty, array, all) = if matches!(k, "getTag" | "getAllTags") {
                (TAG, TAG_ARRAY, "allTags")
            } else {
                (ATTRIBUTE, ATTRIBUTE_ARRAY, "allAttributes")
            };
            let id = l.classes.load(ty)?;
            c.push(Call(l.initialize(id)));
            if k.starts_with("getAll") {
                c.extend([GlobalGet(global!(ty, all, array)), Call(l.object_clone())]);
            } else {
                nonnull(0, l, &mut c);
                c.extend([
                    GlobalGet(global!(ty, "lookup", MAP_TYPE)),
                    LocalGet(0),
                    call!(MAP, "get", GET),
                ]);
            }
        }
        (HTML, "getTagForStyleConstantsKey") => {
            nonnull(0, l, &mut c);
            for ty in [TAG, STYLE] {
                let id = l.classes.load(ty)?;
                c.push(Call(l.initialize(id)));
            }
            for (key, tag) in [
                ("Bold", "B"),
                ("Italic", "I"),
                ("Underline", "U"),
                ("StrikeThrough", "STRIKE"),
                ("Superscript", "SUP"),
                ("Subscript", "SUB"),
                ("FontFamily", "FONT"),
                ("FontSize", "FONT"),
            ] {
                c.extend([
                    LocalGet(0),
                    GlobalGet(global!(STYLE, key, VALUE)),
                    RefEq,
                    If(E),
                    GlobalGet(global!(TAG, tag, TAG_TYPE)),
                    Return,
                    End,
                ]);
            }
            c.push(RefNull(NULL_REF));
        }
        (HTML, "getIntegerAttributeValue") => {
            locals.push(PAYLOAD);
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(ATTR, "getAttribute", GET),
                LocalTee(3),
                RefIsNull,
                If(E),
                LocalGet(2),
                Return,
                End,
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                I32Eqz,
                If(E),
            ]);
            throw(Builtin::ClassCastException, l, &mut c);
            c.extend([
                End,
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(3),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "parseInt", "(Ljava/lang/String;)I"),
                    false,
                )?),
                Return,
                End,
                Unreachable,
                End,
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/lang/NumberFormatException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(3),
                Throw(exceptions::TAG),
                End,
                LocalGet(2),
            ]);
        }
        (TAG | ATTRIBUTE, "<clinit>") => {
            let context = l.classes.load(unjw_swing::api::style_context::CONTEXT)?;
            c.push(Call(l.initialize(context)));
            let tag = n == TAG;
            let count = names(tag).count();
            let (ty, arr, all) = if tag {
                (TAG_TYPE, TAG_ARRAY, "allTags")
            } else {
                (ATTRIBUTE_TYPE, ATTRIBUTE_ARRAY, "allAttributes")
            };
            let array = l.classes.load(arr)?;
            let id = l.allocate(class, MAP)?;
            let map_init = l
                .construct(class, &method(MAP, "<init>", "()V"), id, id)?
                .context("HTML keys")?;
            let key_id = l.allocate(class, n)?;
            let key_init = l
                .construct(
                    class,
                    &method(n, "<init>", if tag { TAG_INIT } else { INIT }),
                    key_id,
                    key_id,
                )?
                .context("HTML key")?;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                l.new_object(id),
                LocalTee(0),
                Call(map_init),
                I32Const(count as i32),
                l.new_array(array),
                LocalSet(1),
            ]);
            for (i, key) in keys(tag).enumerate() {
                let text = label(key);
                c.extend([l.new_object(key_id), LocalTee(2), lit(l, &text)]);
                if tag {
                    let model = Tag(text.clone());
                    c.extend([
                        I32Const(i32::from(model.breaks_flow())),
                        I32Const(i32::from(model.is_block())),
                    ]);
                }
                c.extend([Call(key_init), LocalGet(2), GlobalSet(global!(n, key, ty))]);
                c.extend([
                    LocalGet(2),
                    Call(l.call(
                        class,
                        &method(
                            unjw_swing::api::style_context::CONTEXT,
                            "registerStaticAttributeKey",
                            unjw_swing::api::style_io::REGISTER,
                        ),
                        false,
                    )?),
                ]);

                if i < count {
                    c.extend([
                        LocalGet(1),
                        cast(array),
                        I32Const(i as i32),
                        LocalGet(2),
                        ArraySet(array),
                        LocalGet(0),
                        lit(l, &text),
                        LocalGet(2),
                        call!(
                            MAP,
                            "put",
                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        Drop,
                    ]);
                }
            }
            c.extend([
                LocalGet(0),
                GlobalSet(global!(n, "lookup", MAP_TYPE)),
                LocalGet(1),
                GlobalSet(global!(n, all, arr)),
            ]);
        }
        (TAG | ATTRIBUTE, "<init>") => {
            if m.descriptor != "()V" {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, slot(l, class, m, n, "name", TEXT)?),
                ]);
            }
            if m.descriptor == TAG_INIT {
                for (i, key) in [(2, "breakTag"), (3, "blockTag")] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(i),
                        store(class, slot(l, class, m, n, key, "Z")?),
                    ]);
                }
            }
        }
        (TAG | ATTRIBUTE, "toString") => {
            field(class, read_slot(l, class, m, n, "name", TEXT)?, 0, &mut c)
        }
        (TAG, "isBlock" | "breaksFlow") => field(
            class,
            read_slot(
                l,
                class,
                m,
                n,
                if k == "isBlock" {
                    "blockTag"
                } else {
                    "breakTag"
                },
                "Z",
            )?,
            0,
            &mut c,
        ),
        (TAG, "isParagraph" | "isPreformatted") => {
            let check: &[&str] = if k == "isParagraph" {
                &["P", "IMPLIED", "DT", "H1", "H2", "H3", "H4", "H5", "H6"]
            } else {
                &["PRE", "TEXTAREA"]
            };
            for &field in check {
                c.extend([
                    LocalGet(0),
                    GlobalGet(global!(TAG, field, TAG_TYPE)),
                    RefEq,
                    If(E),
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            c.push(I32Const(0));
        }
        (UNKNOWN, "<init>") => {
            let id = l.classes.load(TAG)?;
            let ctor = l
                .construct(class, &method(TAG, "<init>", INIT), id, class)?
                .context("unknown tag")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        (UNKNOWN, "equals") => c.extend([
            LocalGet(1),
            RefTestNonNull(HeapType::Concrete(class)),
            If(BlockType::Result(ValType::I32)),
            LocalGet(0),
            call!(TAG, "toString", READ),
            LocalGet(1),
            call!(TAG, "toString", READ),
            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            Else,
            I32Const(0),
            End,
        ]),
        (UNKNOWN, "hashCode") => c.extend([
            LocalGet(0),
            call!(TAG, "toString", READ),
            call!(STR, "hashCode", "()I"),
        ]),
        _ => bail!("unexpected HTML key method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
