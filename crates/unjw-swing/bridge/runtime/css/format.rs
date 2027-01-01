use super::*;
pub(in super::super) fn format<T: 'static>(
    mut c: Caller<'_, T>,
    source: Rooted<ArrayRef>,
    argument: Rooted<ArrayRef>,
    mode: i32,
    n: i32,
) -> Result<Rooted<ArrayRef>> {
    let text = guest::format::format(
        &string(&mut c, &source)?,
        &string(&mut c, &argument)?,
        mode,
        n,
    );
    char_array(&mut c, &source, text.encode_utf16())
}
