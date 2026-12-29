//! Conditional requests use the headers as modified by filters. Dates are
//! compared at HTTP's second precision, without rounding modification time up.
use super::*;
use std::time::UNIX_EPOCH;

fn time(value: &str) -> Option<i64> {
    let date = httpdate::parse_http_date(value.trim()).ok()?;
    i64::try_from(date.duration_since(UNIX_EPOCH).ok()?.as_secs()).ok()
}

fn matches_tag(list: &str, tag: &str, weak: bool) -> bool {
    if list.trim() == "*" {
        return true;
    }
    // A comma and backslash are legal opaque tag octets. A backslash
    // doesn't escape the closing quote in an entity-tag.
    let mut quoted = false;
    list.split(|ch| {
        if ch == '"' {
            quoted = !quoted;
        }
        ch == ',' && !quoted
    })
    .any(|s| {
        let s = s.trim();
        if weak {
            s.strip_prefix("W/").unwrap_or(s) == tag.strip_prefix("W/").unwrap_or(tag)
        } else {
            !tag.starts_with("W/") && s == tag
        }
    })
}

fn evaluate(
    method: &str,
    tag: Option<&str>,
    modified: Option<i64>,
    conditions: [Option<&str>; 4],
) -> i32 {
    let [required, excluded, since, until] = conditions;
    if tag.is_none() && modified.is_none() {
        return if required.is_some() { 412 } else { 0 };
    }
    let read = matches!(method, "GET" | "HEAD");
    if let (Some(list), Some(tag)) = (required, tag) {
        if !matches_tag(list, tag, false) {
            return 412;
        }
    } else if let (Some(date), Some(limit)) = (modified, until.and_then(time))
        && date > limit
    {
        return 412;
    }
    if let (Some(list), Some(tag)) = (excluded, tag) {
        if matches_tag(list, tag, true) {
            return if read { 304 } else { 412 };
        }
    } else if read
        && let (Some(date), Some(limit)) = (modified, since.and_then(time))
        && date <= limit
    {
        return 304;
    }
    0
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RestPreconditions.name(),
        |mut caller: Caller<'_, T>, inputs: GuestArray, dated: i32, millis: i64| -> Result<i32> {
            let items = strings(&mut caller, &inputs)?;
            let [Some(method), tag, required, excluded, since, until] = items.as_slice() else {
                return Ok(412);
            };
            Ok(evaluate(
                method,
                tag.as_deref(),
                (dated != 0).then(|| millis.div_euclid(1000)),
                [
                    required.as_deref(),
                    excluded.as_deref(),
                    since.as_deref(),
                    until.as_deref(),
                ],
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RestSelectVariant.name(),
        |mut caller: Caller<'_, T>, pending: Handle, inputs: GuestArray| -> Result<i32> {
            let items = strings(&mut caller, &inputs)?;
            let [media, language, encoding, variants @ ..] = items.as_slice() else {
                return Ok(-2);
            };
            let mut vary = Vec::new();
            for (i, name) in ["Accept", "Accept-Language", "Accept-Encoding"]
                .into_iter()
                .enumerate()
            {
                if variants.chunks_exact(3).any(|v| v[i].is_some()) {
                    vary.push(name);
                }
            }
            let selected = abi::rest_media::select_variant(
                media.as_deref(),
                language.as_deref(),
                encoding.as_deref(),
                variants,
            );
            let mut guard = host_ref::<Pending, _>(&caller, &pending, "invalid REST exchange")?
                .lock_unpoisoned();
            let Some(exchange) = guard.as_mut() else {
                return Ok(-2);
            };
            if !vary.is_empty() {
                exchange
                    .response_headers
                    .insert(hyper::header::VARY, vary.join(", ").parse()?);
            }
            Ok(selected.map_or(-1, |i| i as i32))
        },
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conditional_read_and_write() {
        let tag = Some("\"a,b\"");
        let date = Some(1);
        let time = Some("Thu, 01 Jan 1970 00:00:01 GMT");
        let weak = Some("\"x\", W/\"a,b\"");
        assert_eq!(evaluate("GET", tag, date, [None, weak, None, None]), 304);
        assert_eq!(evaluate("PUT", tag, date, [None, weak, None, None]), 412);
        assert_eq!(evaluate("GET", tag, date, [weak, None, None, None]), 412);
        assert_eq!(
            evaluate("GET", tag, date, [tag, Some("\"x\""), time, None]),
            0
        );
        assert_eq!(evaluate("HEAD", None, date, [None, None, time, None]), 304);
        assert_eq!(
            evaluate("PUT", None, Some(2), [None, None, None, time]),
            412
        );
        assert_eq!(
            evaluate("POST", None, None, [Some("*"), None, None, None]),
            412
        );
        assert_eq!(
            evaluate("GET", None, None, [None, Some("*"), None, None]),
            0
        );
    }
}
