//! Printable factories, frame discovery, page counting and print progress.
use super::*;
use unjw_swing::api::{
    editor_kit::PANE, html as html_api, html_iterator as iterator, html_kit,
    text_print::support as s, views::printing::PRINT_PAGE,
};
const VECTOR: &str = "java/util/Vector";
const CONTAINER: &str = "java/awt/Container";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(
        k,
        "getPrintable" | "createPrintingStatus" | "collectFrames" | "getInt"
    ) {
        nonnull(0, l, &mut c);
    }
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$sig:expr,$val:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $val,
                store(class, slot(l, class, m, n, $key, $sig)?),
            ])
        };
    }
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $sig),
                    matches!($owner, s::BASE | s::COUNTING | "java/util/List"),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(l.call(class, &method($owner, $key, $sig), false)?)
        };
    }
    macro_rules! init {($owner:expr,$sig:expr,$idx:expr $(,$arg:expr)*)=>{{
        let ty=l.allocate(class,$owner)?;
        let ctor=l.construct(class,&method($owner,"<init>",$sig),ty,ty)?.context("print helper")?;
        c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($idx),$($arg,)*Call(ctor)]);
    }}}
    match (n, k) {
        (s::STATUS, "<init>") => {
            put!("parent", s::COMPONENT_TYPE, LocalGet(1));
            put!("job", JOB_TYPE, LocalGet(2));
        }
        (s::STATUS, "createPrintingStatus") => {
            locals.push(PAYLOAD);
            init!(n, s::STATUS_INIT, 2, LocalGet(0), LocalGet(1));
            c.push(LocalGet(2));
        }
        (s::STATUS, "isAborted") => get!("aborted", "Z"),
        (s::STATUS, "dispose") => put!("page", "I", I32Const(0)),
        (s::STATUS, "showModal") => {
            // JOptionPane.createDialog is headless in the supported AWT backend.
            throw(
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                l,
                &mut c,
            );
        }
        (s::STATUS, "createNotificationPrintable") => {
            locals.push(PAYLOAD);
            init!(s::NOTIFY, s::NOTIFY_INIT, 2, LocalGet(0), LocalGet(1));
            c.push(LocalGet(2));
        }
        (s::STATUS, "getInt") => {
            locals.push(PAYLOAD);
            let int = "java/lang/Integer";
            c.extend([
                LocalGet(0),
                stat!(
                    unjw_swing::api::laf::MANAGER,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(int)?)),
                If(E),
                LocalGet(2),
                call!(int, "intValue", "()I"),
                Return,
                End,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/String")?)),
                If(E),
                Block(E),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(2),
                stat!(int, "parseInt", "(Ljava/lang/String;)I"),
                Return,
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/lang/NumberFormatException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(2),
                Throw(exceptions::TAG),
                End,
                End,
                End,
                LocalGet(1),
            ]);
        }
        (s::STATUS, "updateStatus") => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                I32Const(1),
                I32Add,
                store(class, slot(l, class, m, n, "page", "I")?),
            ]);
        }
        (s::NOTIFY, "<init>") => {
            nonnull(2, l, &mut c);
            put!("this$0", s::STATUS_TYPE, LocalGet(1));
            put!("printDelegatee", s::PRINT_TYPE, LocalGet(2));
        }
        (s::NOTIFY, "print") => {
            locals.push(I);
            get!("printDelegatee", s::PRINT_TYPE);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(s::BASE, k, PRINT_PAGE),
                LocalTee(4),
                I32Const(1),
                I32Ne,
                If(E),
            ]);
            get!("this$0", s::STATUS_TYPE);
            c.extend([call!(s::STATUS, "isAborted", "()Z"), I32Eqz, If(E)]);
            get!("this$0", s::STATUS_TYPE);
            c.extend([
                LocalGet(3),
                call!(s::STATUS, "updateStatus", "(I)V"),
                End,
                End,
                LocalGet(4),
            ]);
        }
        (PRINTABLE, "getNumberOfPages") => get!("pageCount", "I"),
        (PRINTABLE, "getPrintable") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let tag = l.classes.load(html_api::TAG)?;
            let frame = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: html_api::TAG.into(),
                        name: "FRAME".into(),
                        descriptor: html_api::TAG_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                If(E),
                LocalGet(0),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(html_kit::DOC)?)),
                If(E),
                LocalGet(3),
                Call(l.initialize(tag)),
                GlobalGet(frame),
                call!(html_kit::DOC, "getIterator", iterator::GET_ITERATOR),
                call!(iterator::ITERATOR, "isValid", "()Z"),
                If(E),
            ]);
            init!(VECTOR, "()V", 3);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                stat!(n, "collectFrames", s::COLLECT),
                LocalGet(3),
                call!(VECTOR, "size", "()I"),
                I32Eqz,
                If(E),
            ]);
            init!("javax/swing/CellRendererPane", "()V", 4);
            c.extend([
                LocalGet(4),
                LocalGet(0),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                ),
                Drop,
                LocalGet(4),
                I32Const(500),
                I32Const(500),
                call!(AWT, "setSize", "(II)V"),
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                stat!(n, "collectFrames", s::COLLECT),
                End,
            ]);
            init!(s::COMPOUND_PRINT, s::LIST_INIT, 4, LocalGet(3));
            c.extend([LocalGet(4), Return, End, End, End]);
            init!(PRINTABLE, CTOR, 3, LocalGet(0), LocalGet(1), LocalGet(2));
            c.push(LocalGet(3));
        }
        (PRINTABLE, "collectFrames") => {
            locals.extend([I, PAYLOAD]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(0),
                call!(CONTAINER, "getComponentCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(4),
                call!(CONTAINER, "getComponent", "(I)Ljava/awt/Component;"),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                If(BlockType::Result(I)),
                LocalGet(5),
            ]);
            let tagged = l.classes.load(s::TAGGED)?;
            l.type_test(tagged, &mut c);
            c.extend([Else, I32Const(0), End]);
            c.extend([
                If(E),
                LocalGet(1),
                LocalGet(5),
                LocalGet(2),
                LocalGet(3),
                stat!(n, "getPrintable", s::MAKE),
                call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                Else,
                LocalGet(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(CONTAINER)?)),
                If(E),
                LocalGet(5),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                stat!(n, k, s::COLLECT),
                End,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        (s::COMPOUND_PRINT, "<init>") => {
            locals.extend([PAYLOAD, I]);
            init!(VECTOR, "()V", 2);
            put!("printables", s::VECTOR_TYPE, LocalGet(2));
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(1),
                call!("java/util/List", "size", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(2),
                LocalGet(1),
                LocalGet(3),
                call!("java/util/List", "get", "(I)Ljava/lang/Object;"),
                call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        (s::COMPOUND_PRINT, "getNumberOfPages") => get!("offset", "I"),
        (s::COMPOUND_PRINT, "print") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("printables", s::VECTOR_TYPE);
            c.extend([
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(4),
                call!(VECTOR, "size", "()I"),
                I32Eqz,
                BrIf(1),
                LocalGet(4),
                I32Const(0),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                LocalTee(5),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
            ]);
            get!("offset", "I");
            c.extend([
                I32Sub,
                call!(s::BASE, "print", PRINT_PAGE),
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                cast(class),
            ]);
            get!("offset", "I");
            c.extend([
                LocalGet(5),
                call!(s::COUNTING, "getNumberOfPages", "()I"),
                I32Add,
                store(class, slot(l, class, m, n, "offset", "I")?),
                LocalGet(4),
                I32Const(0),
                call!(VECTOR, "removeElementAt", "(I)V"),
                Br(0),
                End,
                End,
                I32Const(1),
            ]);
        }
        _ => bail!("unknown Swing printable {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
