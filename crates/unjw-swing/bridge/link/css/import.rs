//! Failed imports are ignored as in StyleSheet. The guest URL handler is
//! responsible for access decisions and the guest stream is always closed.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $key, $d), false)?.0)
        };
    }
    let reader = "java/io/InputStreamReader";
    let ty = l.allocate(class, reader)?;
    let init = l
        .construct(
            class,
            &method(reader, "<init>", "(Ljava/io/InputStream;)V"),
            ty,
            ty,
        )?
        .context("stylesheet reader")?;
    c.push(Block(E));
    exceptions::open_catch(&mut c);
    c.extend([
        LocalGet(1),
        call!("java/net/URL", "openStream", "()Ljava/io/InputStream;"),
        LocalSet(2),
        l.new_object(ty),
        LocalTee(3),
        LocalGet(2),
        Call(init),
        LocalGet(0),
        LocalGet(3),
        LocalGet(1),
        call!(spec::SHEET, "loadRules", spec::LOAD),
        Br(2),
    ]);
    exceptions::close_catch(&mut c);
    c.extend([Drop, End, LocalGet(2), RefIsNull, If(E), Return, End]);
    exceptions::open_catch(&mut c);
    c.extend([
        LocalGet(2),
        call!("java/io/InputStream", "close", "()V"),
        Return,
    ]);
    exceptions::close_catch(&mut c);
    c.extend([Drop, End]);
    Ok(Body::new(vec![PAYLOAD; 2], c))
}
