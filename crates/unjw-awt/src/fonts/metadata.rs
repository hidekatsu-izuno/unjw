//! Logical family aliases and Java font specifications.
use super::*;

fn decode(spec: &str) -> (&str, i32, i32) {
    let sep = if spec.contains('-') { '-' } else { ' ' };
    let mut size = 12;
    let mut head = spec;
    if let Some((left, n)) = spec.rsplit_once(sep) {
        if let Ok(v) = n.parse::<i32>() {
            if v > 0 {
                size = v;
            }
            head = left;
        } else if n.is_empty() {
            head = left;
        }
    }
    let mut style = 0;
    if let Some((left, s)) = head.rsplit_once(sep) {
        if let Some(i) = ["plain", "bold", "italic", "bolditalic"]
            .iter()
            .position(|v| s.eq_ignore_ascii_case(v))
        {
            style = i as i32;
            head = left;
        }
    }
    (head, style, size)
}

fn describe(face: &Face, name: &str, style: i32, size: i32, created: bool, op: i32) -> String {
    let family = if created {
        None
    } else {
        match name.to_ascii_lowercase().as_str() {
            "serif" | "timesroman" => Some("Serif"),
            "sansserif" | "helvetica" => Some("SansSerif"),
            "dialoginput" => Some("DialogInput"),
            "monospaced" | "courier" => Some("Monospaced"),
            "dejavu sans" | "dejavu serif" | "dejavu sans mono" => None,
            _ => Some("Dialog"),
        }
    };
    let suffix = ["plain", "bold", "italic", "bolditalic"][style as usize & 3];
    let family_name = family
        .map(str::to_owned)
        .unwrap_or_else(|| face.metadata(false));
    match op {
        0 => family_name,
        1 | 2 => family.map(|f| format!("{f}.{suffix}")).unwrap_or_else(|| {
            if op == 1 {
                face.name()
            } else {
                face.metadata(true)
            }
        }),
        _ => format!("java.awt.Font[family={family_name},name={name},style={suffix},size={size}]"),
    }
}

pub(super) fn link<T: 'static>(l: &mut Linker<T>) -> Result<()> {
    l.func_wrap(
        abi::MODULE,
        Import::FontDescribe.name(),
        |mut c: Caller<'_, T>,
         h: Handle,
         chars: GuestArray,
         style: i32,
         size: i32,
         created: i32,
         op: i32| {
            let name = string(&mut c, &chars)?;
            let out = describe(
                get::<Arc<Face>, _>(&c, &h)?,
                &name,
                style,
                size,
                created != 0,
                op,
            );
            char_array(&mut c, &chars, out.encode_utf16())
        },
    )?;
    l.func_wrap(
        abi::MODULE,
        Import::FontDecode.name(),
        |mut c: Caller<'_, T>, chars: GuestArray| -> Result<_> {
            let spec = string(&mut c, &chars)?;
            let (name, style, size) = decode(&spec);
            Ok((
                char_array(&mut c, &chars, name.encode_utf16())?,
                style,
                size,
            ))
        },
    )?;
    Ok(())
}
