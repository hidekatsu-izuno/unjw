//! URL access goes through guest URLConnection and overridable getStream.
//! No host fetch or alternate source is used for a failed request.
mod charset;
mod http;
mod loader;
mod retry;
mod size;
use super::*;
use unjw_swing::api::{
    attributes::GET,
    editor_kit::{page as pg, pane::SINGLE},
    html, html_iterator as iter, html_kit,
    text::SET_DOC,
};
use unjw_swing::api::{text::BASE_DOC, worker::WORKER};
const URL: &str = pg::URL;
const CONN: &str = "java/net/URLConnection";
const C: &str = "javax/swing/JComponent";
const READER: &str = "java/io/InputStreamReader";
const STREAM: &str = "stream";
const RECT: &str = "java/awt/Rectangle";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if m.name == "setCharsetFromContentTypeParameters" {
        return charset::bind(l, class);
    }
    if pg::SIZE.contains(&(m.name.as_str(), m.descriptor.as_str())) {
        return size::bind(l, class, m);
    }
    if m.class != PANE {
        return loader::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    nonnull(0, l, &mut c);
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $d), matches!($t, DOC | ATTR))?
                    .0,
            )
        };
    }
    macro_rules! new {($t:expr,$d:expr,$local:expr $(,$a:expr)*)=>{{
let id=l.allocate(class,$t)?;
let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("page dependency")?;
c.extend([l.new_object(id),LocalTee($local),$($a,)*Call(ctor)]);
}}}
    macro_rules! key {
        ($t:expr,$name:expr,$ty:expr) => {{
            let ty = l.classes.load($t)?;
            let slot = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $name.into(),
                        descriptor: $ty.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(slot)]);
        }};
    }
    macro_rules! doc {
        () => {
            c.extend([LocalGet(0), call!(TEXT_COMPONENT, "getDocument", GET_DOC)])
        };
    }
    macro_rules! kit {
        () => {
            c.extend([LocalGet(0), call!(PANE, "getEditorKit", GET_KIT)])
        };
    }
    macro_rules! connection {
        ($value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(
                    class,
                    slot(l, class, m, PANE, "pageConnection", pg::CONNECTION)?,
                ),
            ])
        };
    }
    macro_rules! property {
        () => {
            call!(
                DOC,
                "putProperty",
                "(Ljava/lang/Object;Ljava/lang/Object;)V"
            )
        };
    }
    macro_rules! get {
        () => {
            call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;")
        };
    }
    macro_rules! invalid {
        () => {{
            c.extend([LocalGet(1), RefIsNull, If(E)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IOException),
                lit!("invalid url"),
                &mut c,
            );
            c.push(End);
        }};
    }
    match k {
        "firePageChange" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            call!(C, "firePropertyChange", d),
        ]),
        "<init>" => {
            let init = l
                .construct(class, &method(PANE, k, "()V"), class, class)?
                .context("editor pane")?;
            c.extend([
                LocalGet(0),
                Call(init),
                LocalGet(0),
                LocalGet(1),
                call!(PANE, "setPage", d),
            ]);
        }
        "getPage" => {
            locals.push(PAYLOAD);
            doc!();
            c.extend([lit!(STREAM), get!()]);
            let url = l.classes.load(URL)?;
            l.checked_cast(url, 1, &mut c);
        }
        "initializeModel" => {
            locals.extend([PAYLOAD; 3]);
            kit!();
            c.extend([
                call!(KIT, "createDefaultDocument", GET_DOC),
                LocalTee(2),
                lit!(STREAM),
                LocalGet(1),
                property!(),
            ]);
            field(
                class,
                read_slot(l, class, m, PANE, "pageConnection", pg::CONNECTION)?,
                0,
                &mut c,
            );
            c.extend([
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                lit!(STREAM),
                LocalGet(3),
                call!(CONN, "getURL", pg::GET_PAGE),
                property!(),
            ]);
            for (name, getter) in [
                ("content-type", "getContentType"),
                ("content-encoding", "getContentEncoding"),
            ] {
                c.extend([
                    LocalGet(3),
                    call!(CONN, getter, MIME),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    lit!(name),
                    LocalGet(4),
                    property!(),
                    End,
                ]);
            }
            c.push(End);
            connection!(RefNull(NULL_REF));
            c.push(LocalGet(2));
        }
        "getStream" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                call!(URL, "openConnection", "()Ljava/net/URLConnection;"),
                LocalSet(2),
            ]);
            http::setup(l, class, &mut c)?;
            c.extend([
                LocalGet(2),
                call!(CONN, "getContentType", MIME),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(3),
                call!(PANE, "setContentType", SINGLE),
                End,
            ]);
            connection!(LocalGet(2));
            c.extend([
                LocalGet(2),
                call!(CONN, "getInputStream", "()Ljava/io/InputStream;"),
            ]);
        }
        "setPage" if d == SINGLE => {
            invalid!();
            locals.push(PAYLOAD);
            new!(URL, SINGLE, 2, LocalGet(1));
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(PANE, "setPage", pg::SET_PAGE),
            ]);
        }
        "setPage" => {
            invalid!();
            // 2 previous page, 3 fragment, 4 input, 5 new document, 6 connection,
            // 7 worker or bounds, 8 external form, 9 fragment separator.
            locals.extend([PAYLOAD; 7]);
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                call!(PANE, "getPage", pg::GET_PAGE),
                LocalSet(2),
                LocalGet(1),
                call!(URL, "getRef", MIME),
                LocalTee(3),
                RefIsNull,
                LocalGet(1),
                LocalGet(2),
                call!(URL, "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                I32And,
                If(E),
            ]);
            new!(
                RECT,
                "(IIII)V",
                7,
                I32Const(0),
                I32Const(0),
                I32Const(1),
                I32Const(1)
            );
            c.extend([
                LocalGet(0),
                LocalGet(7),
                call!(C, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                End,
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(1),
                Else,
                LocalGet(2),
                LocalGet(1),
                call!(URL, "sameFile", "(Ljava/net/URL;)Z"),
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
            ]);
            // Some URL handlers include the fragment in sameFile. A fragment
            // change alone should scroll within the document without another
            // stream request. Retain the entire query and escaped '#' bytes.
            for url in [2, 1] {
                c.extend([
                    LocalGet(url),
                    call!(URL, "toExternalForm", MIME),
                    LocalTee(8),
                    I32Const('#' as i32),
                    call!("java/lang/String", "indexOf", "(I)I"),
                    LocalTee(9),
                    I32Const(0),
                    I32LtS,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(8),
                    Else,
                    LocalGet(8),
                    I32Const(0),
                    LocalGet(9),
                    call!("java/lang/String", "substring", "(II)Ljava/lang/String;"),
                    End,
                ]);
            }
            c.extend([
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                End,
                End,
            ]);
            http::post_data(l, class, &mut c)?;
            c.extend([RefIsNull, I32Eqz, I32Or, If(E)]);
            let task = slot(l, class, m, PANE, "pageLoader", pg::TASK)?;
            field(class, task, 0, &mut c);
            c.extend([
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(7),
                I32Const(1),
                call!(WORKER, "cancel", "(Z)Z"),
                Drop,
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, task),
                End,
            ]);
            macro_rules! schedule {
                ($idx:expr) => {{
                    let base = l.classes.load(BASE_DOC)?;
                    c.extend([
                        LocalGet($idx),
                        RefTestNonNull(HeapType::Concrete(base)),
                        If(E),
                        LocalGet($idx),
                        call!(BASE_DOC, "getAsynchronousLoadPriority", "()I"),
                        I32Const(0),
                        I32GeS,
                        If(E),
                    ]);
                    if $idx == 5 {
                        c.extend([
                            LocalGet(0),
                            LocalGet(5),
                            call!(TEXT_COMPONENT, "setDocument", SET_DOC),
                        ]);
                    }
                    let loader = l.allocate(class, pg::LOADER)?;
                    new!(pg::LOADER, "()V", 7);
                    for ((key, ty), index) in pg::FIELDS.into_iter().zip([0, 2, 1, 5, 4]) {
                        c.extend([
                            LocalGet(7),
                            cast(loader),
                            LocalGet(index),
                            store(loader, slot(l, class, m, pg::LOADER, key, ty)?),
                        ]);
                    }
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(7),
                        store(class, task),
                        LocalGet(7),
                        call!(WORKER, "execute", "()V"),
                        Return,
                        End,
                        End,
                    ]);
                }};
            }
            doc!();
            c.push(LocalSet(6));
            schedule!(6);
            connection!(RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(PANE, "getStream", pg::STREAM),
                LocalSet(4),
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(PANE, "initializeModel", pg::MODEL),
                LocalSet(5),
            ]);
            schedule!(5);
            c.extend([
                LocalGet(0),
                LocalGet(4),
                LocalGet(5),
                call!(PANE, "read", pg::LOAD),
                LocalGet(0),
                LocalGet(5),
                call!(TEXT_COMPONENT, "setDocument", SET_DOC),
                End,
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(3),
                call!(PANE, "scrollToReference", SINGLE),
            ]);
            doc!();
            c.extend([
                lit!(STREAM),
                LocalGet(1),
                property!(),
                End,
                LocalGet(0),
                lit!("page"),
                LocalGet(2),
                LocalGet(1),
                call!(
                    C,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "read" => {
            locals.extend([PAYLOAD; 3]);
            if d == pg::READ_STREAM {
                let html = l.classes.load(html_kit::DOC)?;
                let editor = l.classes.load(html_kit::KIT)?;
                c.extend([LocalGet(2), RefTestNonNull(HeapType::Concrete(html))]);
                kit!();
                c.extend([
                    RefTestNonNull(HeapType::Concrete(editor)),
                    I32And,
                    If(E),
                    LocalGet(0),
                    LocalGet(2),
                    call!(TEXT_COMPONENT, "setDocument", SET_DOC),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(PANE, "read", pg::LOAD),
                    Return,
                    End,
                ]);
                kit!();
                c.extend([
                    call!(KIT, "createDefaultDocument", GET_DOC),
                    LocalTee(3),
                    lit!(STREAM),
                    LocalGet(2),
                    property!(),
                ]);
            } else {
                c.extend([LocalGet(2), LocalSet(3)]);
                locals.push(PAYLOAD);
                retry::prepare(l, class, &mut c)?;
            }
            c.extend([
                LocalGet(0),
                lit!("charset"),
                call!(
                    C,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(4),
                RefIsNull,
                If(E),
            ]);
            new!(READER, "(Ljava/io/InputStream;)V", 5, LocalGet(1));
            c.push(Else);
            new!(
                READER,
                "(Ljava/io/InputStream;Ljava/lang/String;)V",
                5,
                LocalGet(1),
                LocalGet(4)
            );
            c.push(End);
            c.push(Block(E));
            exceptions::open_catch(&mut c);
            kit!();
            c.extend([
                LocalGet(5),
                LocalGet(3),
                I32Const(0),
                call!(KIT, "read", READ),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            c.push(LocalSet(4));
            if d == pg::LOAD {
                retry::retry(l, class, &mut c)?;
                c.extend([LocalGet(5), call!(READER, "close", "()V")]);
            }
            let bad = l.classes.load(unjw_swing::api::text::BAD)?;
            c.extend([
                LocalGet(4),
                RefTestNonNull(HeapType::Concrete(bad)),
                If(E),
                LocalGet(4),
                call!("java/lang/Throwable", "getMessage", MIME),
                LocalSet(4),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IOException),
                LocalGet(4),
                &mut c,
            );
            c.extend([End, LocalGet(4), Throw(exceptions::TAG), End]);
            if d == pg::LOAD {
                c.extend([LocalGet(5), call!(READER, "close", "()V")]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    call!(TEXT_COMPONENT, "setDocument", SET_DOC),
                ]);
            }
        }
        "scrollToReference" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            let html_doc = l.classes.load(html_kit::DOC)?;
            doc!();
            c.extend([
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(html_doc)),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(2),
            ]);
            key!(html::TAG, "A", html::TAG_TYPE);
            c.extend([
                call!(html_kit::DOC, "getIterator", iter::GET_ITERATOR),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                call!(iter::ITERATOR, "isValid", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(3),
                call!(iter::ITERATOR, "getAttributes", iter::ATTRS),
            ]);
            key!(html::ATTRIBUTE, "NAME", html::ATTRIBUTE_TYPE);
            c.extend([
                call!(ATTR, "getAttribute", GET),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(1),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(0),
                LocalGet(3),
                call!(iter::ITERATOR, "getStartOffset", "()I"),
                LocalTee(5),
                call!(TEXT_COMPONENT, "modelToView", "(I)Ljava/awt/Rectangle;"),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            let rect = l.classes.load(RECT)?;
            c.extend([
                LocalGet(6),
                cast(rect),
                LocalGet(0),
                call!(C, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                cast(rect),
                W::StructGet {
                    struct_type_index: rect,
                    field_index: read_slot(l, class, m, RECT, "height", "I")?,
                },
                store(rect, slot(l, class, m, RECT, "height", "I")?),
                LocalGet(0),
                LocalGet(6),
                call!(C, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                LocalGet(0),
                LocalGet(5),
                call!(TEXT_COMPONENT, "setCaretPosition", "(I)V"),
                End,
                End,
                End,
                LocalGet(3),
                call!(iter::ITERATOR, "next", "()V"),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown editor page operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
