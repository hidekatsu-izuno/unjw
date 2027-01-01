//! HTTP-specific handling stays on the application's URLConnection implementation.
use super::*;
const HTTP: &str = "java/net/HttpURLConnection";
const DATA: &str = "java/io/DataOutputStream";
const POST: &str = "javax.swing.JEditorPane.postdata";
pub(super) fn post_data<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        LocalGet(0),
        Call(
            l.virtual_call(
                class,
                &method(TEXT_COMPONENT, "getDocument", GET_DOC),
                false,
            )?
            .0,
        ),
        Call(l.string_literal(&POST.encode_utf16().collect::<Vec<_>>()).1),
        Call(
            l.virtual_call(
                class,
                &method(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                true,
            )?
            .0,
        ),
    ]);
    Ok(())
}
// Locals 2 connection, 3 form body or Location, 4 output stream, 5 writer or URL, 6 status.
pub(super) fn setup<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    macro_rules! call {
        ($owner:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($owner, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    let http = l.classes.load(HTTP)?;
    c.extend([
        LocalGet(2),
        RefTestNonNull(HeapType::Concrete(http)),
        If(E),
        LocalGet(2),
        I32Const(0),
        call!(HTTP, "setInstanceFollowRedirects", "(Z)V"),
    ]);
    post_data(l, class, c)?;
    c.extend([
        LocalTee(3),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(2),
        I32Const(1),
        call!(CONN, "setDoOutput", "(Z)V"),
        LocalGet(2),
        lit!("Content-Type"),
        lit!("application/x-www-form-urlencoded"),
        call!(
            CONN,
            "setRequestProperty",
            "(Ljava/lang/String;Ljava/lang/String;)V"
        ),
        LocalGet(2),
        call!(CONN, "getOutputStream", "()Ljava/io/OutputStream;"),
        LocalSet(4),
    ]);
    let writer = l.allocate(class, DATA)?;
    let init = l
        .construct(
            class,
            &method(DATA, "<init>", "(Ljava/io/OutputStream;)V"),
            writer,
            writer,
        )?
        .context("form output")?;
    c.extend([
        l.new_object(writer),
        LocalTee(5),
        LocalGet(4),
        Call(init),
        Block(E),
    ]);
    exceptions::open_catch(c);
    c.extend([
        LocalGet(5),
        LocalGet(3),
        call!(DATA, "writeBytes", SINGLE),
        Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        LocalSet(3),
        LocalGet(5),
        call!(DATA, "close", "()V"),
        LocalGet(3),
        Throw(exceptions::TAG),
        End,
        LocalGet(5),
        call!(DATA, "close", "()V"),
        End,
    ]);
    c.extend([
        LocalGet(2),
        call!(HTTP, "getResponseCode", "()I"),
        LocalTee(6),
        I32Const(300),
        I32GeS,
        LocalGet(6),
        I32Const(399),
        I32LeS,
        I32And,
        If(E),
        LocalGet(2),
        lit!("Location"),
        call!(
            CONN,
            "getHeaderField",
            "(Ljava/lang/String;)Ljava/lang/String;"
        ),
        LocalSet(3),
    ]);
    let url = l.allocate(class, URL)?;
    let new = l
        .construct(
            class,
            &method(URL, "<init>", "(Ljava/net/URL;Ljava/lang/String;)V"),
            url,
            url,
        )?
        .context("redirect url")?;
    c.extend([
        l.new_object(url),
        LocalTee(5),
        LocalGet(1),
        LocalGet(3),
        Call(new),
        LocalGet(0),
        LocalGet(5),
        call!(PANE, "getStream", pg::STREAM),
        Return,
        End,
        End,
    ]);
    Ok(())
}
