//! Convert AWT pages to 72dpi RGB PNGs, one IPP document per page.
use super::*;
use crate::wasm::bytecode::printattr::{self, Class as Attr};
pub(super) const FIELDS: &[ValType] = &[R, R, R, R, R, I, I, I];
const SERVICE: u32 = 0;
const NAME: u32 = 1;
const PAINTER: u32 = 2;
const FORMAT: u32 = 3;
const PAGES: u32 = 4;
const COPIES: u32 = 5;
const CANCELLED: u32 = 6;
const ACTIVE: u32 = 7;
const JOB: Builtin = B(PrinterJob);
const PAGE: Builtin = B(PageFormat);
const BOOK: Builtin = B(Pageable);
const ERROR: Builtin = B(PrinterException);

fn lit<T: Read + Seek>(s: &str, l: &mut Linker<T>) -> W<'static> {
    W::Call(concat::word(s, l))
}
pub(super) fn emit<T: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Method(owner, n, d, _) = m;
    let mut locals = vec![];
    match n {
        "<init>" => {}
        "getPrinterJob" => {
            printservice::default_service(l, c)?;
            c.extend([
                lit("Java Printing", l),
                NIL,
                NIL,
                NIL,
                W::I32Const(1),
                W::I32Const(0),
                W::I32Const(0),
                W::StructNew(l.builtin_instance(B(RasterJob))),
            ]);
        }
        "lookupPrintServices" => {
            let array = l.classes.load("[Ljavax/print/PrintService;")?;
            locals.push(R);
            printservice::default_service(l, c)?;
            c.extend([
                W::LocalTee(0),
                W::RefIsNull,
                W::If(E),
                W::I32Const(0),
                W::ArrayNewDefault(array),
                W::Return,
                W::End,
                W::LocalGet(0),
                W::ArrayNewFixed {
                    array_type_index: array,
                    array_size: 1,
                },
            ])
        }
        "lookupStreamPrintServices" => {
            let array = l.classes.load("[Ljavax/print/StreamPrintServiceFactory;")?;
            c.extend([W::I32Const(0), W::ArrayNewDefault(array)])
        }
        "getPrintService" if owner == PrinterJob => c.push(NIL),
        "setPrintService" if owner == PrinterJob => throw(ERROR, l, c),
        "getPrintService" => field(class, SERVICE, 0, c),
        "setPrintService" => {
            c.extend([W::LocalGet(1), W::RefIsNull, W::If(E)]);
            exceptions::throw_new_with_message(
                l.exception(ERROR),
                lit("Service cannot be null", l),
                c,
            );
            c.push(W::End);
            // Never redirect a third-party service to the host's configured printer.
            let provider = l
                .classes
                .load_builtin(Builtin::PrintService(printservice::Class::Service));
            c.push(W::LocalGet(1));
            l.type_test(provider, c);
            c.extend([W::I32Eqz, W::If(E)]);
            exceptions::throw_new_with_message(
                l.exception(ERROR),
                lit("Unsupported print service", l),
                c,
            );
            c.push(W::End);
            set(class, SERVICE, W::LocalGet(1), c)
        }
        "setPrintable" => {
            set(class, PAINTER, W::LocalGet(1), c);
            set(class, PAGES, NIL, c);
            c.extend([W::LocalGet(0), cast(class)]);
            if d.contains("PageFormat") {
                c.push(W::LocalGet(2))
            } else {
                pages::default_page(l, c)
            }
            c.push(write(class, FORMAT));
        }
        "setPageable" => {
            nonnull(1, l, c);
            set(class, PAGES, W::LocalGet(1), c);
            set(class, PAINTER, NIL, c);
            set(class, FORMAT, NIL, c)
        }
        "defaultPage" if d == DEFAULT_PAGE => {
            c.push(W::LocalGet(0));
            pages::default_page(l, c);
            c.push(call(
                JOB,
                "defaultPage",
                "(Ljava/awt/print/PageFormat;)Ljava/awt/print/PageFormat;",
                l,
            )?)
        }
        "defaultPage" => {
            nonnull(1, l, c);
            pages::default_page(l, c)
        }
        "getPageFormat" => {
            locals.extend([R, R, I]);
            c.extend([
                W::LocalGet(0),
                call(JOB, "getPrintService", "()Ljavax/print/PrintService;", l)?,
                W::LocalSet(3),
                W::LocalGet(0),
                call(JOB, "defaultPage", DEFAULT_PAGE, l)?,
                W::LocalSet(2),
                W::LocalGet(3),
                W::RefIsNull,
                W::LocalGet(1),
                W::RefIsNull,
                W::I32Or,
                W::If(E),
                W::LocalGet(2),
                W::Return,
                W::End,
            ]);
            printattr::request_attribute(Attr::OrientationRequested, 1, l, c)?;
            c.extend([
                W::LocalTee(3),
                W::RefIsNull,
                W::I32Eqz,
                W::If(E),
                W::LocalGet(3),
                call(Builtin::PrintAttr(Attr::EnumSyntax), "getValue", "()I", l)?,
                W::LocalSet(4),
            ]);
            for (attr, orientation) in [(3, 1), (4, 0), (5, 2)] {
                c.extend([
                    W::LocalGet(4),
                    W::I32Const(attr),
                    W::I32Eq,
                    W::If(E),
                    W::LocalGet(2),
                    W::I32Const(orientation),
                    call(PAGE, "setOrientation", "(I)V", l)?,
                    W::End,
                ]);
            }
            c.extend([W::End, W::LocalGet(2)]);
        }
        "validatePage" => locals = pages::validate(l, c)?,

        "printDialog" | "pageDialog" => throw(HEADLESS, l, c),
        "setCopies" => set(class, COPIES, W::LocalGet(1), c),
        "getCopies" => field(class, COPIES, 0, c),
        "getJobName" => field(class, NAME, 0, c),
        "setJobName" => {
            nonnull(1, l, c);
            set(class, NAME, W::LocalGet(1), c)
        }
        "getUserName" => c.extend([
            lit("user.name", l),
            lit("", l),
            W::Call(static_call(
                class,
                Builtin::System,
                "getProperty",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                l,
            )?),
        ]),
        "isCancelled" => {
            // A completed or aborted job no longer reports an active cancellation.
            field(class, ACTIVE, 0, c);
            field(class, CANCELLED, 0, c);
            c.push(W::I32And);
        }
        "cancel" => {
            field(class, ACTIVE, 0, c);
            c.push(W::If(E));
            set(class, CANCELLED, W::I32Const(1), c);
            c.push(W::End)
        }
        "print" if d != "()V" && owner == RasterJob => {
            locals.extend([R, I, R]);
            field(class, NAME, 0, c);
            c.push(W::LocalSet(2));
            field(class, COPIES, 0, c);
            c.push(W::LocalSet(3));
            c.push(W::Block(E));
            exceptions::open_catch(c);
            for (kind, base, desc, slot) in [
                (Attr::Copies, Attr::IntegerSyntax, "()I", COPIES),
                (
                    Attr::JobName,
                    Attr::TextSyntax,
                    "()Ljava/lang/String;",
                    NAME,
                ),
            ] {
                printattr::request_attribute(kind, 1, l, c)?;
                c.extend([
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(4),
                    call(Builtin::PrintAttr(base), "getValue", desc, l)?,
                    write(class, slot),
                    W::End,
                ]);
            }
            c.extend([W::LocalGet(0), call(JOB, "print", "()V", l)?, W::Br(2)]);
            exceptions::close_catch(c);
            set(class, NAME, W::LocalGet(2), c);
            set(class, COPIES, W::LocalGet(3), c);
            c.extend([W::Throw(exceptions::TAG), W::End]);
            set(class, NAME, W::LocalGet(2), c);
            set(class, COPIES, W::LocalGet(3), c);
        }
        "print" if d != "()V" => c.extend([W::LocalGet(0), call(JOB, "print", "()V", l)?]),
        "print" => locals = render(class, l, c)?,
        _ => unreachable!(),
    }
    Ok(locals)
}

fn render<T: Read + Seek>(class: u32, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    const INDEX: u32 = 1;
    const COUNT: u32 = 2;
    const DRAW: u32 = 3;
    const PAGE_INFO: u32 = 4;
    const WIDTH: u32 = 5;
    const HEIGHT: u32 = 6;
    const IMAGE: u32 = 7;
    const GRAPHICS: u32 = 8;
    const BUFFER: u32 = 9;
    const RESULT: u32 = 10;
    const PAPER: u32 = 11;
    const LEFT: u32 = 12;
    const TOP: u32 = 13;
    const RIGHT: u32 = 14;
    const BOTTOM: u32 = 15;
    const BITMAP: Builtin = Builtin::Desktop(D::BufferedImage);
    const G: Builtin = Builtin::Desktop(D::Graphics);
    const OUTPUT: Builtin = Builtin::Document(documents::Class::ByteArrayOutput);
    field(class, SERVICE, 0, c);
    c.extend([W::RefIsNull, W::If(E)]);
    exceptions::throw_new_with_message(l.exception(ERROR), lit("No print service found.", l), c);
    c.push(W::End);
    field(class, COPIES, 0, c);
    c.extend([W::I32Const(0), W::I32LeS, W::If(E), W::Return, W::End]);
    field(class, PAGES, 0, c);
    c.extend([W::RefIsNull, W::If(E)]);
    field(class, PAINTER, 0, c);
    c.extend([W::LocalTee(DRAW), W::RefIsNull, W::If(E), W::Return, W::End]);
    field(class, FORMAT, 0, c);
    c.extend([
        W::LocalSet(PAGE_INFO),
        W::I32Const(-1),
        W::LocalSet(COUNT),
        W::Else,
    ]);
    field(class, PAGES, 0, c);
    c.extend([
        call(BOOK, "getNumberOfPages", "()I", l)?,
        W::LocalSet(COUNT),
        W::End,
    ]);
    set(class, CANCELLED, W::I32Const(0), c);
    set(class, ACTIVE, W::I32Const(1), c);
    c.push(W::Block(E));
    exceptions::open_catch(c);
    c.extend([
        W::Block(E),
        W::Loop(E),
        W::LocalGet(INDEX),
        W::LocalGet(COUNT),
        W::I32GeU,
        W::BrIf(1),
    ]);
    field(class, PAGES, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(E)]);
    for (name, desc, target) in [
        ("getPageFormat", "(I)Ljava/awt/print/PageFormat;", PAGE_INFO),
        ("getPrintable", "(I)Ljava/awt/print/Printable;", DRAW),
    ] {
        field(class, PAGES, 0, c);
        c.extend([
            W::LocalGet(INDEX),
            call(BOOK, name, desc, l)?,
            W::LocalSet(target),
        ])
    }
    c.push(W::End);
    for (name, target) in [("getWidth", WIDTH), ("getHeight", HEIGHT)] {
        c.extend([
            W::LocalGet(PAGE_INFO),
            call(PAGE, name, "()D", l)?,
            W::F64Ceil,
            W::I32TruncSatF64S,
            W::LocalTee(target),
            W::I32Const(0),
            W::I32LeS,
            W::If(E),
        ]);
        throw(ERROR, l, c);
        c.push(W::End);
    }
    let (image, init) = collections::constructor(class, BITMAP, "(III)V", l)?;
    c.extend([
        W::StructNewDefault(image),
        W::LocalTee(IMAGE),
        W::LocalGet(WIDTH),
        W::LocalGet(HEIGHT),
        W::I32Const(1),
        W::Call(init),
        W::LocalGet(IMAGE),
        call(BITMAP, "createGraphics", "()Ljava/awt/Graphics2D;", l)?,
        W::LocalTee(PAPER),
        W::LocalSet(GRAPHICS),
    ]);
    // Reuse the image's actual graphics state and expose PrinterGraphics.
    let surface = l.classes.load_builtin(Builtin::Desktop(D::SunGraphics2D));
    for i in 0..D::SunGraphics2D.fields().len() as u32 {
        field(surface, i, GRAPHICS, c)
    }
    let printer = l.builtin_instance(B(PrinterSurface));
    let colors = Builtin::Desktop(D::Color);
    let black = l.object_constant(colors, "black").index;
    c.extend([
        W::LocalGet(0),
        W::StructNew(printer),
        W::LocalTee(GRAPHICS),
        W::I32Const(0),
        W::I32Const(0),
        W::LocalGet(WIDTH),
        W::LocalGet(HEIGHT),
        call(G, "fillRect", "(IIII)V", l)?,
        W::LocalGet(GRAPHICS),
        W::GlobalGet(black),
        call(G, "setColor", "(Ljava/awt/Color;)V", l)?,
    ]);
    c.push(W::LocalGet(GRAPHICS));
    for (name, slot) in [
        ("getImageableX", LEFT),
        ("getImageableY", TOP),
        ("getImageableWidth", RIGHT),
        ("getImageableHeight", BOTTOM),
    ] {
        c.extend([
            W::LocalGet(PAGE_INFO),
            call(PAGE, name, "()D", l)?,
            W::I32TruncSatF64S,
            W::LocalTee(slot),
        ]);
    }
    c.push(call(G, "setClip", "(IIII)V", l)?);
    c.extend([
        W::LocalGet(DRAW),
        W::LocalGet(GRAPHICS),
        W::LocalGet(PAGE_INFO),
        W::LocalGet(INDEX),
        call(B(Printable), "print", PRINT, l)?,
        W::LocalSet(RESULT),
        W::LocalGet(GRAPHICS),
        call(G, "dispose", "()V", l)?,
    ]);
    field(class, CANCELLED, 0, c);
    c.push(W::If(E));
    throw(B(PrinterAbortException), l, c);
    c.push(W::End);
    c.extend([W::LocalGet(RESULT), W::BrIf(1)]);
    // Printable may replace its user clip or change the transform. Enforce
    // the original device margins on the raster before submitting the page.
    let fill = call(G, "fillRect", "(IIII)V", l)?;
    for (start, end, size, vertical) in [(LEFT, RIGHT, WIDTH, true), (TOP, BOTTOM, HEIGHT, false)] {
        c.extend([
            W::LocalGet(start),
            W::LocalGet(end),
            W::I32Add,
            W::LocalSet(end),
        ]);
        for trailing in [false, true] {
            let pos = if trailing {
                W::LocalGet(end)
            } else {
                W::I32Const(0)
            };
            c.push(W::LocalGet(PAPER));
            if vertical {
                c.extend([pos, W::I32Const(0)]);
            } else {
                c.extend([W::I32Const(0), pos, W::LocalGet(WIDTH)]);
            }
            if trailing {
                c.extend([W::LocalGet(size), W::LocalGet(end), W::I32Sub]);
            } else {
                c.push(W::LocalGet(start));
            }
            if vertical {
                c.push(W::LocalGet(HEIGHT));
            }
            c.push(fill.clone());
        }
    }
    c.extend([W::LocalGet(PAPER), call(G, "dispose", "()V", l)?]);
    let (output, init) = collections::constructor(class, OUTPUT, "()V", l)?;
    let write = static_call(
        class,
        Builtin::Desktop(D::ImageIo),
        "write",
        "(Ljava/awt/image/RenderedImage;Ljava/lang/String;Ljava/io/OutputStream;)Z",
        l,
    )?;
    c.extend([
        W::StructNewDefault(output),
        W::LocalTee(BUFFER),
        W::Call(init),
        W::LocalGet(IMAGE),
        lit("png", l),
        W::LocalGet(BUFFER),
        W::Call(write),
        W::I32Eqz,
        W::If(E),
    ]);
    throw(ERROR, l, c);
    c.push(W::End);
    c.extend([
        W::LocalGet(BUFFER),
        call(OUTPUT, "toByteArray", "()[B", l)?,
        W::LocalSet(BUFFER),
    ]);
    field(class, SERVICE, 0, c);
    field(class, NAME, 0, c);
    c.extend([lit("image/png", l), W::LocalGet(BUFFER)]);
    field(class, COPIES, 0, c);
    printservice::submit_copies(l, c)?;
    c.extend([W::I32Const(255), W::I32GtU, W::If(E)]);
    exceptions::throw_new_with_message(
        l.exception(ERROR),
        lit("IPP print submission failed", l),
        c,
    );
    c.push(W::End);
    c.extend([
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    c.push(W::Br(2));
    exceptions::close_catch(c);
    set(class, ACTIVE, W::I32Const(0), c);
    c.extend([W::Throw(exceptions::TAG), W::End]);
    set(class, ACTIVE, W::I32Const(0), c);
    Ok(vec![I, I, R, R, I, I, R, R, R, I, R, I, I, I, I])
}
