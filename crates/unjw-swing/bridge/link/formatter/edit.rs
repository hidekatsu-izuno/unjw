//! Install a formatter's guest hooks on the active field. A formatter
//! clone retains the value conversion policy but never the attached field.
use super::*;
use unjw_swing::api::{
    caret,
    editor_kit::ACTIONS,
    formatter::edit as x,
    text::{self, filter as doc},
    text_actions as actions,
};
mod commands;
mod filter;
mod international;
mod widget;
const I: ValType = ValType::I32;
const GET: &str = "()Ljava/lang/Object;";
const SET: &str = "(Ljava/lang/Object;)V";
const PARSE_ERROR: &str = "java/text/ParseException";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn start(c: &mut Vec<W<'static>>) {
    c.extend([
        Block(EMPTY),
        Block(BlockType::Result(PAYLOAD)),
        TryTable(
            EMPTY,
            std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                tag: exceptions::TAG,
                label: 0,
            }]),
        ),
    ]);
}
pub(super) fn parse_error<R: Read + Seek>(
    l: &mut Linker<R>,
    idx: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([Br(2), End, Unreachable, End, LocalTee(idx)]);
    let id = l.classes.load(PARSE_ERROR)?;
    l.type_test(id, c);
    c.extend([
        I32Eqz,
        If(EMPTY),
        LocalGet(idx),
        Throw(exceptions::TAG),
        End,
    ]);
    Ok(())
}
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
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! special {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    match (n, k) {
        (DEFAULT_FORMAT, "editingField" | "markEditValid" | "rejectEdit") => {
            c.push(LocalGet(0));
            let target = match k {
                "editingField" => "getFormattedTextField",
                "markEditValid" => {
                    c.push(LocalGet(1));
                    "setEditValid"
                }
                _ => "invalidEdit",
            };
            c.push(call!(FORMATTER, target, d));
        }
        (FORMATTED, "getActions" | "setFormatterActions") | (x::COMMIT | x::CANCEL, _) => {
            return commands::bind(l, class, m, c);
        }
        (FORMATTED | x::HANDLER, _) => return widget::bind(l, class, m, c),
        (x::FILTER | x::NAV, _) => return filter::bind(l, class, m, c),
        (INTERNATIONAL, "getActions" | "getFields") | (x::STEP, _) => {
            return international::bind(l, class, m, c);
        }
        (FORMATTER, "getDocumentFilter" | "getNavigationFilter" | "getActions") => {
            c.push(RefNull(NULL_REF))
        }
        (FORMATTER, "invalidEdit") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(FORMATTER, "getFormattedTextField", x::READ_FIELD),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                call!(FORMATTED, k, d),
                End,
            ]);
        }
        (FORMATTER, "uninstall") => c.extend([
            LocalGet(0),
            I32Const(0),
            call!(FORMATTER, "configureField", "(Z)V"),
        ]),
        (FORMATTER, "configureField") => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                call!(FORMATTER, "getFormattedTextField", x::READ_FIELD),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                call!(TEXT_COMPONENT, "getDocument", text::GET_DOC),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(text::BASE_DOC)?)),
                If(EMPTY),
            ]);
            for (idx, reader, get, ty, writer, set) in [
                (
                    3,
                    "getDocumentFilter",
                    doc::GET_FILTER,
                    text::BASE_DOC,
                    "setDocumentFilter",
                    "(Ljavax/swing/text/DocumentFilter;)V",
                ),
                (
                    2,
                    "getNavigationFilter",
                    caret::GET_NAV,
                    TEXT_COMPONENT,
                    "setNavigationFilter",
                    "(Ljavax/swing/text/NavigationFilter;)V",
                ),
                (
                    2,
                    "getActions",
                    ACTIONS,
                    FORMATTED,
                    "setFormatterActions",
                    x::SET_ACTIONS,
                ),
            ] {
                c.extend([
                    LocalGet(idx),
                    LocalGet(1),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    call!(FORMATTER, reader, get),
                    Else,
                    RefNull(NULL_REF),
                    End,
                    call!(ty, writer, set),
                ]);
                if idx == 3 {
                    c.push(End);
                }
            }
        }
        (_, "clone") => {
            locals.push(PAYLOAD);
            let parent = match n {
                FORMATTER => "java/lang/Object",
                DEFAULT_FORMAT => FORMATTER,
                _ => DEFAULT_FORMAT,
            };
            c.extend([LocalGet(0), special!(parent, k, d), LocalSet(1)]);
            let clears: &[(&str, &str)] = match n {
                FORMATTER => &[("field", FIELD_TYPE)],
                DEFAULT_FORMAT => &[
                    ("documentFilter", doc::FILTER_DESC),
                    ("navigationFilter", caret::NAV_TYPE),
                ],
                _ => &[],
            };
            for &(key, ty) in clears {
                c.extend([
                    LocalGet(1),
                    cast(class),
                    RefNull(NULL_REF),
                    store(class, slot(l, class, m, n, key, ty)?),
                ]);
            }
            c.push(LocalGet(1));
        }
        (DEFAULT_FORMAT, "getDocumentFilter" | "getNavigationFilter") => {
            let (key, ty, owner) = if k == "getDocumentFilter" {
                ("documentFilter", doc::FILTER_DESC, x::FILTER)
            } else {
                ("navigationFilter", caret::NAV_TYPE, x::NAV)
            };
            let idx = slot(l, class, m, n, key, ty)?;
            let id = l.allocate(class, owner)?;
            let init = l
                .construct(class, &method(owner, "<init>", x::DF_INIT), id, id)?
                .context("formatter filter")?;
            locals.push(PAYLOAD);
            super::field(class, idx, 0, &mut c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, idx),
                End,
                LocalGet(1),
            ]);
        }
        (_, "install") => {
            let parent = if n == DEFAULT_FORMAT {
                FORMATTER
            } else {
                DEFAULT_FORMAT
            };
            c.extend([
                LocalGet(0),
                LocalGet(1),
                special!(parent, k, d),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            if n == MASK {
                locals.push(PAYLOAD);
                start(&mut c);
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    LocalGet(1),
                    call!(FORMATTED, "getValue", GET),
                    call!(FORMATTER, "valueToString", DISPLAY),
                    call!(FORMATTER, "stringToValue", PARSE),
                    W::Drop,
                ]);
                parse_error(l, 2, &mut c)?;
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    call!(FORMATTER, "setEditValid", "(Z)V"),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    call!(TEXT_COMPONENT, "setCaretPosition", "(I)V"),
                ]);
            }
        }
        _ => bail!("unknown formatter edit method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
