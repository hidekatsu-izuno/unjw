//! Dispatch public printing overloads to the AWT printer job, preserving
//! virtual overrides for custom printables and table editors.
use super::super::sorter::enum_field;
use super::*;
use unjw_swing::api::{column::CELL, table_edit::CURRENT, views::printing::*};
mod page;
pub(in super::super) const JOB: &str = "java/awt/print/PrinterJob";
pub(in super::super) const HEADLESS: &str = "java/awt/GraphicsEnvironment";
pub(in super::super) const SUBMIT: &str = "(Ljavax/print/attribute/PrintRequestAttributeSet;)V";
pub(in super::super) fn attributes<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    slot: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let name = "javax/print/attribute/HashPrintRequestAttributeSet";
    let ty = l.allocate(class, name)?;
    let init = l
        .construct(class, &method(name, "<init>", "()V"), ty, ty)?
        .context("print attributes")?;
    c.extend([
        LocalGet(slot),
        RefIsNull,
        If(EMPTY),
        l.new_object(ty),
        LocalTee(slot),
        Call(init),
        End,
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if m.class == PRINTABLE {
        return page::bind(l, class, m);
    }
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == CELL)?.0)
        };
    }
    macro_rules! headless {
        () => {
            Call(l.call(class, &method(HEADLESS, "isHeadless", "()Z"), false)?)
        };
    }
    match m.descriptor.as_str() {
        GET_PRINTABLE => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, PRINTABLE)?;
            let init = l
                .construct(class, &method(PRINTABLE, "<init>", CTOR), ty, ty)?
                .context("table printable")?;
            c.extend([
                l.new_object(ty),
                LocalTee(4),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(init),
                LocalGet(4),
            ]);
        }
        "()Z" => {
            let mode = l.classes.load(MODE)?;
            c.extend([
                Call(l.initialize(mode)),
                LocalGet(0),
                GlobalGet(enum_field(l, class, m, MODE, "FIT_WIDTH")?),
                call!(TABLE, "print", PRINT_MODE),
            ]);
        }
        PRINT_MODE => c.extend([
            LocalGet(0),
            LocalGet(1),
            RefNull(NULL_REF),
            RefNull(NULL_REF),
            call!(TABLE, "print", FORMATTED),
        ]),
        FORMATTED => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                headless!(),
                I32Eqz,
                LocalTee(4),
                RefNull(NULL_REF),
                LocalGet(4),
                call!(TABLE, "print", OPTIONS),
            ]);
        }
        OPTIONS => {
            for i in 0..=6 {
                c.push(LocalGet(i));
            }
            c.extend([RefNull(NULL_REF), call!(TABLE, "print", SERVICE)]);
        }
        SERVICE => {
            locals.push(PAYLOAD);
            c.extend([headless!(), If(EMPTY)]);
            for (id, msg) in [
                (4, "Can't show print dialog."),
                (6, "Can't run interactively."),
            ] {
                c.extend([LocalGet(id), If(EMPTY)]);
                let literal = Call(l.string_literal(&msg.encode_utf16().collect::<Vec<_>>()).1);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Desktop(
                        crate::wasm::bytecode::desktop::Class::HeadlessException,
                    )),
                    literal,
                    &mut c,
                );
                c.push(End);
            }
            c.extend([
                End,
                Call(l.call(
                    class,
                    &method(JOB, "getPrinterJob", "()Ljava/awt/print/PrinterJob;"),
                    false,
                )?),
                LocalSet(8),
                LocalGet(0),
                call!(TABLE, "isEditing", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "getCellEditor", CURRENT),
                call!(CELL, "stopCellEditing", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(TABLE, "getCellEditor", CURRENT),
                call!(CELL, "cancelCellEditing", "()V"),
                End,
                End,
            ]);
            attributes(l, class, 5, &mut c)?;
            c.extend([
                LocalGet(8),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(TABLE, "getPrintable", GET_PRINTABLE),
                call!(JOB, "setPrintable", "(Ljava/awt/print/Printable;)V"),
                LocalGet(7),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(8),
                LocalGet(7),
                call!(JOB, "setPrintService", "(Ljavax/print/PrintService;)V"),
                End,
                LocalGet(4),
                If(EMPTY),
                LocalGet(8),
                LocalGet(5),
                call!(
                    JOB,
                    "printDialog",
                    "(Ljavax/print/attribute/PrintRequestAttributeSet;)Z"
                ),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                End,
                LocalGet(8),
                LocalGet(5),
                call!(JOB, "print", SUBMIT),
                I32Const(1),
            ]);
        }
        _ => bail!("unknown table print overload {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
