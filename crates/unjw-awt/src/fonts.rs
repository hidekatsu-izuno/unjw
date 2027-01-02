//! Headless font handles and shaped runs owned by the Java objects.
mod affine;
mod gradient;
mod path2d;
mod blit;
mod clip;
mod drawing;
mod engine;
mod hints;
pub use hsb::link as link_hsb;
pub use numeric::link as link_numeric;
pub use affine::link as link_affine;
pub use path2d::link as link_path2d;
pub use gradient::link as link_gradient;
pub use blit::link as link_blit;
pub use clip::link as link_clip;

pub use hints::{HintKeys, link_hints};
mod layout;
mod pixels;
mod metadata;
mod hsb;
mod measure;
mod numeric;
mod raster;
mod vector;
mod strike;
use strike::Strike;

use unjw_host_wasmtime::{GuestArray, char_array, string};
use engine::{Face, Glyph};
use unjw::wasm::archive_runtime::{self as abi, Import};
use std::sync::{Arc, OnceLock};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, error::Context};

use unjw_host_wasmtime::Handle;

fn get<'a, V: 'static, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a V> {
    unjw_host_wasmtime::host_ref(caller, &handle, "invalid font handle")
}

// Resolve logical names without passing application strings to the filesystem.
fn logical(name: &str, style: i32) -> Option<Arc<Face>> {
    static FACES: [OnceLock<Option<Arc<Face>>>; 12] = [const { OnceLock::new() }; 12];
    let family = match name.to_ascii_lowercase().as_str() {
        "serif" | "dejavu serif" => 1,
        "monospaced" | "dialoginput" | "dejavu sans mono" => 2,
        _ => 0,
    };
    let style = style as usize & 3;
    FACES[family * 4 + style]
        .get_or_init(|| {
            let base = ["DejaVuSans", "DejaVuSerif", "DejaVuSansMono"][family];
            let suffix = if family == 1 {
                ["", "-Bold", "-Italic", "-BoldItalic"]
            } else {
                ["", "-Bold", "-Oblique", "-BoldOblique"]
            };
            [style, style & 1, 0].into_iter().find_map(|s| {
                let path = format!("/usr/share/fonts/truetype/dejavu/{base}{}.ttf", suffix[s]);
                Face::new(std::fs::read(path).ok()?).map(Arc::new)
            })
        })
        .clone()
}

fn unshaped(face: &Face, text: &[u16], size: f32, prefer_cmap: bool) -> Vec<Glyph> {
    let mut x = 0.;
    let mut result = Vec::with_capacity(text.len());
    for ch in char::decode_utf16(text.iter().copied()) {
        // Direct glyph mapping keeps malformed UTF-16 distinct from a
        // literal replacement character supplied by the caller.
        let id = ch.as_ref().map_or(0, |c| face.direct_glyph(*c as u32, prefer_cmap));
        let advance = face.advance(id, size);
        result.push(Glyph {
            id: id as i32,
            cluster: result.len() as i32,
            x,
            y: 0.,
            advance,
        });
        x += advance;
        if ch.is_ok_and(|c| c.len_utf16() == 2) {
            result.push(Glyph {
                id: 0xffff,
                cluster: result.len() as i32,
                x,
                y: 0.,
                advance: 0.,
            });
        }
    }
    result
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    layout::link(linker)?;
    metadata::link(linker)?;
    strike::link(linker)?;
    measure::link(linker)?;
    raster::link(linker)?;
    vector::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::FontOpen.name(),
        |mut c: Caller<'_, T>, name: GuestArray, style: i32| {
            let name = string(&mut c, &name)?;
            logical(&name, style)
                .map(|f| ExternRef::new(&mut c, f))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FontCollection.name(),
        |mut c: Caller<'_, T>, input: Handle| -> Result<_> {
            let bytes = unjw_host_wasmtime::take_bytes(&c, &input)?;
            let Some(faces) = Face::collection(bytes) else { return Ok((None, 0i32)) };
            let count = faces.len() as i32;
            Ok((Some(ExternRef::new(&mut c, faces)?), count))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FontFaceAt.name(),
        |mut c: Caller<'_, T>, h: Handle, index: i32| {
            let face = get::<Vec<Arc<Face>>, _>(&c, &h)?
                .get(index as usize).context("invalid font collection index")?.clone();
            ExternRef::new(&mut c, face)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FontLoad.name(),
        |mut c: Caller<'_, T>, input: Handle, format: i32| {
            let bytes = unjw_host_wasmtime::take_bytes(&c, &input)?;
            Face::new_with_format(bytes, format)
                .map(|f| ExternRef::new(&mut c, Arc::new(f)))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::FontName.name(),
        |mut c: Caller<'_, T>, h: Handle, template: GuestArray| {
            let name = get::<Arc<Face>, _>(&c, &h)?.name();
            char_array(&mut c, &template, name.encode_utf16())
        },
    )?;
    for (import, prefer_cmap) in [(Import::FontGlyph, false), (Import::FontGlyphCmap, true)] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |c: Caller<'_, T>, h: Handle, cp: i32| -> Result<i32> {
                let face = get::<Arc<Face>, _>(&c, &h)?;
                Ok(if cp < 0 {
                    face.count()
                } else {
                    face.direct_glyph(cp as u32, prefer_cmap) as i32
                })
            },
        )?;
    }
    linker.func_wrap(abi::MODULE, Import::FontShapeTracked.name(), shape_vector::<T>)?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphInfo.name(),
        |c: Caller<'_, T>, h: Handle, index: i32, kind: i32| -> Result<i32> {
            let vector = vector::read(&c, &h)?;
            if kind == 3 {
                return Ok(vector.flags | i32::from(vector.transformed()));
            }
            let run = &vector.glyphs;
            if kind == 0 {
                return Ok(run.len() as i32);
            }
            let g = run.get(index as usize).context("glyph index")?;
            Ok(if kind == 1 { g.id } else { g.cluster })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphStrikeMetrics.name(),
        |c: Caller<'_, T>, face: Handle, handle: Handle, index: i32, _size: f32, fractional: i32| {
            let face = get::<Arc<Face>, _>(&c, &face)?;
            let vector = vector::read(&c, &handle)?;
            let run = &vector.glyphs;
            let glyph = run.get(index as usize).context("glyph index")?;
            let mut metrics = face.strike_metrics(glyph.id as u32, vector.size, fractional != 0);
            if vector.transformed() || vector.has_font_matrix() {
                let [a, b, _, _, _, _] = vector.combined(index as usize);
                let advance = metrics.0 as f64;
                metrics.0 = (advance * a) as f32;
                metrics.1 = (advance * b) as f32;
            }
            let [x, y, w, h] = vector.ink_bounds(index as usize).unwrap_or_default();
            metrics.2 = x - glyph.x;
            metrics.3 = y - glyph.y;
            metrics.4 = w;
            metrics.5 = h;
            Ok::<_, wasmtime::Error>(metrics)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::GlyphPosition.name(),
        |c: Caller<'_, T>, h: Handle, index: i32| -> Result<(f32, f32)> {
            let vector = vector::read(&c, &h)?;
            let run = &vector.glyphs;
            Ok(if let Some(g) = run.get(index as usize) {
                (g.x, g.y)
            } else {
                vector.end
            })
        },
    )?;
    Ok(())
}

// Tracking is expressed in ems and added after rounding individual glyph
// advances, including for non-fractional FontRenderContexts.
fn tracking_delta(tracking: f32, size: f32) -> f32 {
    if (-1.0..=10.0).contains(&tracking) {
        tracking * size
    } else {
        0.
    }
}

fn shape_vector<T>(
    mut c: Caller<'_, T>,
    h: Handle,
    text: GuestArray,
    start: i32,
    len: i32,
    size: f32,
    mode: i32,
    fractional: i32,
    tracking: f32,
) -> Result<Handle> {
    // OpenJDK's HarfBuzz path passes the full array even with the two
    // NO_CONTEXT flags. The legacy engine uses each bound independently.
    let end = start.checked_add(len).context("glyph range overflow")?;
    let limit = i32::try_from(text.len(&c)?)?;
    wasmtime::ensure!(start >= 0 && len >= 0 && end <= limit, "invalid glyph range");
    let context = engine::CONTEXT_UNITS as i32;
    let bounds = if mode & 16 != 0 { mode } else { 0 };
    let before = if bounds & 2 == 0 { start.min(context) } else { 0 };
    let after = if bounds & 4 == 0 { (limit - end).min(context) } else { 0 };
    let text = unjw_host_wasmtime::char_range(&mut c, &text, start - before, before + len + after)?;
    let range = before as usize..(before + len) as usize;
    let point_size = size;
    let (strike, size) = Strike::load(&c, &h, size)?;
    let face = &strike.face;
    let mut run = if mode < 0 {
        unshaped(face, &text, size, mode == abi::font_features::DIRECT_CMAP)
    } else if mode & 16 != 0 {
        face.shape_legacy(&text, range, point_size, mode & 1 != 0, mode)
    } else {
        face.shape(&text, range, point_size, mode & 1 != 0, mode & 32 != 0, mode)
    };
    // A non-horizontal baseline needs both components of the advance.
    // Keep shaping in font space until the full matrix can be applied.
    let tilted = mode >= 0 && strike.matrix[1] != 0.;
    let mut advances = face.advances(size, fractional != 0);
    let mut end = 0.;
    let mut adjustment = 0.;
    let delta = tracking_delta(tracking, size);
    for g in &mut run {
        let nominal = if mode < 0 { g.advance } else { face.advance(g.id as u32, size) };
        let natural = advances.adjust(g.id, nominal);
        let width = if mode < 0 {
            natural
        } else if tilted {
            let kern = g.advance - face.advance(g.id as u32, point_size);
            natural + kern * if point_size == 0. { 1. } else { size / point_size }
        } else if strike.matrix[0] != 1. || size != point_size {
            // Horizontal shaping reads the strike's x advance. Pair positioning
            // is specified in font units at the original point size.
            let kern = g.advance - face.advance(g.id as u32, point_size);
            strike::project(natural, strike.matrix[0] as f32, fractional != 0) + kern
        } else {
            advances.adjust(g.id, g.advance)
        };
        g.x += adjustment;
        adjustment += width - g.advance;
        // Logical glyph bounds and default layout use the strike independently
        // of the positions selected by the shaping engine.
        g.advance = natural;
        end += width;
    }
    let flags = if mode < 0 {
        if delta == 0. { 0 } else { 2 }
    } else {
        let rtl = mode & 1 != 0;
        let complex = run.iter().enumerate().any(|(i, g)| {
            g.cluster as usize != if rtl { run.len() - 1 - i } else { i }
        });
        // Layout positions are explicit, even when all advances are nominal.
        2 | if complex { 8 } else if rtl { 4 } else { 0 }
    };
    let run = vector::with_matrix(
        face, run, end, size, flags, &strike, fractional != 0, tracking, mode >= 0,
    );
    ExternRef::new(&mut c, run)
}
