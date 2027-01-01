//! Return a fresh Object[][] for ListResourceBundle's per-instance cache.
use super::*;
use unjw_swing::api::bundles;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if m.name == "<init>" {
        let parent = l.classes.load(bundles::LIST)?;
        if let Some(init) = l.construct(
            class,
            &method(bundles::LIST, "<init>", "()V"),
            parent,
            class,
        )? {
            c.extend([LocalGet(0), Call(init)]);
        }
        c.push(End);
        return Ok(Body::new([], c));
    }
    let data = bundles::data(&m.class).context("localized look and feel")?;
    let rows = l.classes.load("[[Ljava/lang/Object;")?;
    let row = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        I32Const(data.lines().count() as i32),
        l.new_array(rows),
        LocalSet(1),
    ]);
    for (i, line) in data.lines().enumerate() {
        let (key, value) = line.split_once('\t').context("resource key/value")?;
        c.extend([I32Const(2), l.new_array(row), LocalSet(2)]);
        for (j, value) in [key, &value.replace("\\n", "\n")].into_iter().enumerate() {
            c.extend([
                LocalGet(2),
                cast(row),
                I32Const(j as i32),
                Call(
                    l.string_literal(&value.encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                ArraySet(row),
            ]);
        }
        c.extend([
            LocalGet(1),
            cast(rows),
            I32Const(i as i32),
            LocalGet(2),
            ArraySet(rows),
        ]);
    }
    c.extend([LocalGet(1), End]);
    Ok(Body::new([PAYLOAD; 2], c))
}
