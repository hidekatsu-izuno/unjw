//! Report diagnostic positions using the original declaration and annotation
//! paths. A synthesized value must not borrow a location from another use.
use super::*;

const DIAGNOSTIC: &str = "javax/tools/Diagnostic$Kind";
const SEQUENCE: &str = "java/lang/CharSequence";
const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
const ARGS: [&str; 5] = [
    DIAGNOSTIC,
    SEQUENCE,
    ELEMENT,
    "javax/lang/model/element/AnnotationMirror",
    "javax/lang/model/element/AnnotationValue",
];
const NONNULL: u8 = 0xc7;
const FALSE: u8 = 0x99;
const DIFFERENT: u8 = 0xa6;

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    for n in 2..ARGS.len() {
        b.method(PUBLIC, "printMessage", &ARGS[..n], "V", |m| {
            for i in 0..=n {
                m.load(i as u16)?;
            }
            for _ in n..ARGS.len() {
                m.op(0x01, 0, 1)?;
            }
            m.call(ENV, "printMessage", &ARGS, "V")?;
            m.ret("V")
        })?;
    }
    b.method(PUBLIC, "printMessage", &ARGS, "V", |m| {
        m.get("quiet", "Z")?;
        let verbose = m.branch(FALSE)?;
        for kind in ["WARNING", "NOTE"] {
            m.load(1)?;
            m.constant(DIAGNOSTIC, kind)?;
            let next = m.branch(DIFFERENT)?;
            m.ret("V")?;
            if kind == "NOTE" {
                m.join(&[next, verbose])?;
            } else {
                m.join(&[next])?;
            }
        }
        for (kind, flag) in [
            ("WARNING", "warned"),
            ("MANDATORY_WARNING", "warned"),
            ("ERROR", "failed"),
        ] {
            m.load(1)?;
            m.constant(DIAGNOSTIC, kind)?;
            let next = m.branch(DIFFERENT)?;
            m.flag(flag)?;
            m.join(&[next])?;
        }
        m.op(0x01, 0, 1)?;
        m.store(6, STR)?;
        annotation(m)?;
        declaration(m)?;
        m.load(6)?;
        let present = m.branch(NONNULL)?;
        m.literal("")?;
        m.store(6, STR)?;
        let print = m.branch(0xa7)?;
        m.join(&[present])?;
        m.load(6)?;
        m.literal(": ")?;
        m.call(STR, "concat", &[STR], STR)?;
        m.store(6, STR)?;
        m.join(&[print])?;
        m.get_static("java/lang/System", "err", "java/io/PrintStream")?;
        m.load(6)?;
        for i in [1, 2] {
            m.load(i)?;
            m.static_call(STR, "valueOf", &[OBJ], STR)?;
            m.call(STR, "concat", &[STR], STR)?;
            if i == 1 {
                m.literal(": ")?;
                m.call(STR, "concat", &[STR], STR)?;
            }
        }
        m.call("java/io/PrintStream", "println", &[STR], "V")?;
        m.ret("V")
    })
}

fn read(m: &mut Method, index: u16, ty: &str, field: &str, result: &str) -> Result<()> {
    m.load(index)?;
    m.cast(ty)?;
    m.read_from(ty, field, result)
}

fn annotation(m: &mut Method) -> Result<()> {
    m.load(3)?;
    let mut done = vec![m.branch(NULL)?];
    m.load(4)?;
    m.instance(USE)?;
    done.push(m.branch(FALSE)?);
    m.load(3)?;
    m.interface(ELEMENT, "getAnnotationMirrors", &[], LIST)?;
    read(m, 4, USE, "root", USE)?;
    m.interface(LIST, "contains", &[OBJ], "Z")?;
    done.push(m.branch(FALSE)?);
    read(m, 4, USE, "location", STR)?;
    m.store(6, STR)?;
    m.load(5)?;
    m.instance(VALUE)?;
    done.push(m.branch(FALSE)?);
    read(m, 5, VALUE, "location", STR)?;
    done.push(m.branch(NULL)?);
    read(m, 5, VALUE, "owner", USE)?;
    done.push(m.branch(NULL)?);
    read(m, 5, VALUE, "owner", USE)?;
    m.read_from(USE, "root", USE)?;
    read(m, 4, USE, "root", USE)?;
    done.push(m.branch(DIFFERENT)?);
    read(m, 5, VALUE, "path", STR)?;
    read(m, 4, USE, "prefix", STR)?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    done.push(m.branch(FALSE)?);
    read(m, 5, VALUE, "location", STR)?;
    m.store(6, STR)?;
    m.join(&done)
}

fn declaration(m: &mut Method) -> Result<()> {
    m.load(6)?;
    let located = m.branch(NONNULL)?;
    let start = m.loop_start()?;
    m.load(3)?;
    m.instance(NODE)?;
    let end = m.branch(FALSE)?;
    read(m, 3, NODE, "location", STR)?;
    m.store(6, STR)?;
    m.load(6)?;
    let found = m.branch(NONNULL)?;
    // Implicit methods have no declaration tree. Default constructors
    // point to their enclosing class.
    m.load(3)?;
    m.interface(ELEMENT, "getKind", &[], ELEMENT_KIND)?;
    m.constant(ELEMENT_KIND, "METHOD")?;
    let method = m.branch(EQUAL)?;
    m.load(3)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.store(3, ELEMENT)?;
    m.repeat(start)?;
    m.join(&[located, end, found, method])
}
