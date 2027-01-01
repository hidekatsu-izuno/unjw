//! Resolve state-dependent values from the guest's Synth style document.
use super::super::http::char_array_from_slice;
use super::*;
use unjw_swing::{
    Rectangle,
    border::Graphics,
    controls::JComponent,
    defaults::Value as Setting,
    panes::Dimension,
    plaf::synth::{ColorType, Matcher, Region, SynthLookAndFeel, SynthResources},
};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
mod image;
mod palette;
pub(super) use image::image;
#[derive(Default)]
struct Resources {
    paths: std::cell::RefCell<Vec<String>>,
}

struct Encoded(i32, Option<String>, [i32; 4]);

fn encode(value: Option<Setting>) -> Option<Encoded> {
    Some(match value? {
        Setting::Text(s) => Encoded(0, Some(s), [0; 4]),
        Setting::Integer(i) => Encoded(1, None, [i, 0, 0, 0]),
        Setting::Boolean(b) => Encoded(2, None, [b as i32, 0, 0, 0]),
        Setting::Color(rgb) => Encoded(3, None, [rgb as i32, 0, 0, 0]),
        Setting::Font {
            family,
            style,
            size,
        } => Encoded(4, Some(family), [style, size, 0, 0]),
        Setting::Insets(i) => Encoded(5, None, [i.top, i.left, i.bottom, i.right]),
        Setting::Dimension(d) => Encoded(6, None, [d.width, d.height, 0, 0]),
        Setting::Float(f) => Encoded(7, None, [f.to_bits() as i32, 0, 0, 0]),
        Setting::Painter(id) => Encoded(20, None, [id as i32, 0, 0, 0]),
        Setting::Icon(id) => {
            let size = unjw_swing::plaf::nimbus::NimbusDefaults::icon_size(id)?;
            Encoded(21, None, [!(id as i32), size.width, size.height, 0])
        }
        _ => return None,
    })
}

impl SynthResources for Resources {
    fn image(&self, path: &str) -> std::result::Result<(usize, Dimension), String> {
        let mut paths = self.paths.borrow_mut();
        let id = paths.len();
        paths.push(path.to_owned());
        Ok((id, Dimension::new(0, 0)))
    }
    fn draw(&self, _: &mut dyn Graphics, _: usize, _: Rectangle, _: Rectangle) {}
    fn pattern(&self, key: &str) -> std::result::Result<Matcher, String> {
        let pattern = ::regex::Regex::new(&format!(r"\A(?:{key})\z")).map_err(|e| e.to_string())?;
        Ok(std::rc::Rc::new(move |s| pattern.is_match(s)))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn value<T: 'static>(
    mut c: Caller<'_, T>,
    xml: Rooted<ArrayRef>,
    name: Option<Rooted<ArrayRef>>,
    region: Option<Rooted<ArrayRef>>,
    state: i32,
    key: Option<Rooted<ArrayRef>>,
    kind: i32,
    base: Obj,
    emit: Option<Func>,
) -> Result<Obj> {
    let emit = emit
        .ok_or_else(|| wasmtime::Error::msg("missing Synth style constructor"))?
        .typed::<(i32, Obj, i32, i32, i32, i32, Obj, Obj), Obj>(&c)?;
    let mut string = |arr: Option<Rooted<ArrayRef>>| -> Result<String> {
        let Some(arr) = arr else {
            return Ok(String::new());
        };
        let mut units = vec![0; arr.len(&c)? as usize];
        arr.copy_i16_range_to_slice(&mut c, 0, &mut units)?;
        Ok(String::from_utf16_lossy(&units))
    };
    let source = string(Some(xml))?;
    let name = string(name)?;
    let region = string(region)?;
    let key = string(key)?;
    let resources = Resources::default();
    let parsed = if matches!(kind, -4 | -3) || (kind == -2 && source.is_empty()) {
        Ok(SynthLookAndFeel::default())
    } else {
        SynthLookAndFeel::load(&source, &resources)
    };
    let mut send =
        |Encoded(tag, text, [a, b, d, e]): Encoded, table: Obj, value: Obj| -> Result<Obj> {
            let chars = if let Some(s) = text {
                Some(
                    char_array_from_slice(&mut c, &xml, &s.encode_utf16().collect::<Vec<_>>())?
                        .to_eqref(),
                )
            } else {
                None
            };
            emit.call(&mut c, (tag, chars, a, b, d, e, table, value))
        };
    let mut parsed = match parsed {
        Ok(p) => p,
        Err(e) => return send(Encoded(-1, Some(e), [0; 4]), None, None),
    };
    if kind == -4 {
        return palette::install(base, &mut send);
    }
    if kind == -3 {
        let value = super::nimbus::lookup(&source, state, &region, &key);
        return match encode(value) {
            Some(value) => send(value, None, None),
            None => Ok(None),
        };
    }
    if kind == -2 {
        let table = send(Encoded(8, None, [0; 4]), None, None)?;
        for key in parsed.defaults.keys().cloned().collect::<Vec<_>>() {
            let value = parsed.defaults.get(&key);
            let entry = image::materialize(value, &parsed, &resources, base, &mut send)?;
            if entry.is_some() {
                send(Encoded(9, Some(key), [0; 4]), table, entry)?;
            }
        }
        return Ok(table);
    }
    if kind < 0 {
        return Ok(None);
    }
    let mut component = JComponent::default();
    component.name = Some(name);
    let style = parsed.style(&component, &Region::new(&region));
    let state = state as u32;
    let value = match kind {
        0 => style
            .get(state, &key)
            .cloned()
            .or_else(|| parsed.defaults.get(&key)),
        1 => style.get(state, "font").cloned(),
        2 => Some(Setting::Insets(style.insets)),
        3 => Some(Setting::Boolean(style.opaque)),
        _ => style
            .color_for_state(
                state,
                match kind {
                    4 => ColorType::Foreground,
                    5 => ColorType::Background,
                    6 => ColorType::TextForeground,
                    7 => ColorType::TextBackground,
                    8 => ColorType::Focus,
                    _ => ColorType::Custom((kind - 4) as u32),
                },
            )
            .map(Setting::Color),
    };
    image::materialize(value, &parsed, &resources, base, &mut send)
}
