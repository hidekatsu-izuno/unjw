//! A PI delimits text in fastxml's event stream. Only content inside the
//! document element uses these markers. Escape matching source targets,
//! including those from expanded entities, before the parser sees them.
use fastxml::event::XmlEvent;
use unjw::wasm::archive_runtime::sax as abi;
use std::io;

const TARGET: &str = "unjw-sax";
pub(crate) const SEPARATOR: &str = "<?unjw-sax?>";
pub(crate) const PREFIX: &str = "<?unjw-sax";
pub(crate) fn reference(out: &mut String, name: &str, legacy: bool) {
    let numeric = name.starts_with('#');
    if numeric {
        out.push_str(SEPARATOR);
    } else {
        out.push_str(&format!("<?unjw-sax +{name}?>"));
        if legacy {
            out.push_str(&format!("<?unjw-sax -{name}?>"));
        }
    }
    out.push('&');
    out.push_str(name);
    out.push(';');
    if numeric || legacy {
        out.push_str(SEPARATOR);
    } else {
        out.push_str(&format!("<?unjw-sax -{name}?>"));
    }
}

pub(super) fn dispatch(
    event: &XmlEvent,
    mut send: impl FnMut(i32, &[String], i32, i32) -> io::Result<()>,
) -> io::Result<bool> {
    let XmlEvent::ProcessingInstruction { target, content } = event else {
        return Ok(false);
    };
    if target == TARGET {
        if let Some(value) = content.as_deref().filter(|s| !s.is_empty()) {
            let kind = if value.starts_with('!') {
                abi::SKIPPED_ENTITY
            } else if value.starts_with('+') {
                abi::START_ENTITY
            } else {
                abi::END_ENTITY
            };
            send(kind, &[value[1..].to_string()], 0, 0)?;
        }
        return Ok(true);
    }
    if let Some(rest) = target.strip_prefix("unjw-sax-") {
        send(
            abi::PROCESSING_INSTRUCTION,
            &[
                format!("{TARGET}{rest}"),
                content.clone().unwrap_or_default(),
            ],
            0,
            0,
        )?;
        return Ok(true);
    }
    Ok(false)
}

pub(super) fn preamble(event: &XmlEvent) -> bool {
    matches!(
        event,
        XmlEvent::Declaration { .. }
            | XmlEvent::ProcessingInstruction { .. }
            | XmlEvent::Comment(_)
    )
}
