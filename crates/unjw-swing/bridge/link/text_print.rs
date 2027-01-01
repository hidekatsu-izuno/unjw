//! Use the guest Document read lock for the entire print job, and restore
//! the original enabled state even when a PrintService rejects the job.
use super::views::printing::{HEADLESS, JOB, SUBMIT, attributes};
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    text::{DOC, GET_DOC, TEXT_COMPONENT},
    text_print::*,
};
mod page;
mod support;
const AWT: &str = "java/awt/Component";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if unjw_swing::api::text_print::support::binding(&m.class)
        || m.class == PRINTABLE && !matches!(m.name.as_str(), "<init>" | "print")
    {
        return support::bind(l, class, m);
    }
    if m.class == PRINTABLE {
        return page::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == DOC)?.0)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;
let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("text print dependency")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
}}}
    macro_rules! restore {
        () => {
            c.extend([
                LocalGet(9),
                If(E),
                LocalGet(0),
                I32Const(1),
                call!(AWT, "setEnabled", "(Z)V"),
                End,
            ])
        };
    }
    if m.class == TASK {
        for (key, ty, id) in [("job", JOB_TYPE, 1), ("attributes", ATTR_TYPE, 2)] {
            if m.name == "<init>" {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(id),
                    store(class, slot(l, class, m, TASK, key, ty)?),
                ]);
            } else {
                field(class, read_slot(l, class, m, TASK, key, ty)?, 0, &mut c);
            }
        }
        if m.name == "run" {
            c.push(call!(JOB, "print", SUBMIT));
        }
    } else {
        match m.descriptor.as_str() {
            GET_PRINTABLE => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    Call(l.call(
                        class,
                        &method(
                            PRINTABLE,
                            "getPrintable",
                            unjw_swing::api::text_print::support::MAKE,
                        ),
                        false,
                    )?),
                ]);
            }
            "()Z" | FORMATTED => {
                c.push(LocalGet(0));
                for id in [1, 2] {
                    c.push(if m.descriptor == FORMATTED {
                        LocalGet(id)
                    } else {
                        RefNull(NULL_REF)
                    });
                }
                c.extend([
                    I32Const(1),
                    RefNull(NULL_REF),
                    RefNull(NULL_REF),
                    I32Const(1),
                    call!(TEXT_COMPONENT, "print", OPTIONS),
                ]);
            }
            OPTIONS => {
                locals.extend([PAYLOAD, PAYLOAD, I]);
                c.extend([
                    Call(l.call(
                        class,
                        &method(JOB, "getPrinterJob", "()Ljava/awt/print/PrinterJob;"),
                        false,
                    )?),
                    LocalSet(7),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(TEXT_COMPONENT, "getPrintable", GET_PRINTABLE),
                    LocalSet(8),
                    LocalGet(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(7),
                    LocalGet(4),
                    call!(JOB, "setPrintService", "(Ljavax/print/PrintService;)V"),
                    End,
                    LocalGet(7),
                    LocalGet(8),
                    call!(JOB, "setPrintable", "(Ljava/awt/print/Printable;)V"),
                ]);
                attributes(l, class, 5, &mut c)?;
                c.extend([
                    LocalGet(3),
                    Call(l.call(class, &method(HEADLESS, "isHeadless", "()Z"), false)?),
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(7),
                    LocalGet(5),
                    call!(
                        JOB,
                        "printDialog",
                        "(Ljavax/print/attribute/PrintRequestAttributeSet;)Z"
                    ),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    End,
                ]);
                init!(TASK, JOB_CTOR, 8, LocalGet(7), LocalGet(5));
                c.extend([
                    LocalGet(0),
                    call!(AWT, "isEnabled", "()Z"),
                    LocalTee(9),
                    If(E),
                    LocalGet(0),
                    I32Const(0),
                    call!(AWT, "setEnabled", "(Z)V"),
                    End,
                    Block(E),
                ]);
                exceptions::open_catch(&mut c);
                c.extend([
                    LocalGet(0),
                    call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                    LocalGet(8),
                    call!(DOC, "render", "(Ljava/lang/Runnable;)V"),
                    Br(2),
                ]);
                exceptions::close_catch(&mut c);
                restore!();
                c.extend([Throw(exceptions::TAG), End]);
                restore!();
                c.push(I32Const(1));
            }
            _ => bail!("unknown text print overload {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
