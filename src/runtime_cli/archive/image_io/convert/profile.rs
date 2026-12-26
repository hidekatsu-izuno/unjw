//! Matrix and tone response curves for profiles supplied by the application.
//! All tag slices borrow the WasmGC array for the duration of one host call.
use super::*;

pub(in crate::runtime_cli::archive::image_io) fn bmp_transform(data: &[u8]) -> Option<Profile<&[u8]>> {
    if data.get(16..20)? != b"RGB " || data.len() % 4 != 0
        || u32::from_be_bytes(data.get(..4)?.try_into().ok()?) as usize != data.len()
    {
        return None;
    }
    let profile = Profile::parse(data, LINEAR, false)?;
    profile.encode_xyz(profile.to_xyz([0.5; 3])?)?;
    Some(profile)
}

pub(in crate::runtime_cli::archive::image_io) fn bmp_profile<T: 'static>(
    mut c: Caller<'_, T>, packed: GuestArray, template: GuestArray,
) -> Result<(GuestArray, Rooted<ExternRef>)> {
    let len = packed.len(&mut c)? as usize;
    wasmtime::ensure!(len <= 4 * 1024 * 1024, "oversized BMP profile");
    let mut data = Vec::with_capacity(len * 4);
    let mut words = [0; 1024];
    for start in (0..len).step_by(1024) {
        let chunk = &mut words[..(len-start).min(1024)];
        packed.copy_i32_range_to_slice(&mut c, start as u32, chunk)?;
        data.extend(chunk.iter().flat_map(|word| word.to_be_bytes()));
    }
    if let Some(pair) = icc::Cmyk::parse(&data) {
        let pair = pair.owned();
        return Ok((bytes_array(&mut c, &template, &data)?, ExternRef::new(&mut c, pair)?));
    }
    let profile = bmp_transform(&data).ok_or_else(|| wasmtime::format_err!("invalid BMP profile"))?.owned();
    let perceptual = data[8] == 4 && matches!(profile, Profile::Tables(_));
    if data[8] == 4 {
        icc::normalize_bmp_curves(&mut data);
    }
    Ok((bytes_array(&mut c, &template, &data)?, ExternRef::new(&mut c, (profile, perceptual))?))
}

pub(in crate::runtime_cli::archive::image_io) fn bmp_pixel<T>(
    c: Caller<'_, T>, value: i32, kind: i32, store: i32, handle: Option<Rooted<ExternRef>>,
) -> Result<i32> {
    let Some(handle) = handle else { return Ok(linear_bmp(value, kind, store != 0)) };
    if kind == CMYK8 {
        let profile = handle.data(&c)?.and_then(|d| d.downcast_ref::<icc::Cmyk<Vec<u8>>>())
            .ok_or_else(|| wasmtime::format_err!("invalid CMYK transform"))?;
        let [k, a, b, d] = value.to_be_bytes();
        let unit = |x: u8| f64::from(x) / 255.;
        return Ok(if store == 0 {
            let [r, g, b] = srgb_bytes(profile.to_xyz([a, b, d, k].map(unit)));
            i32::from_be_bytes([255, r, g, b])
        } else {
            let xyz = to_xyz(SRGB, [a, b, d].map(unit));
            let xyz = if profile.perceptual { perceptual_xyz(xyz) } else { xyz };
            let [c, m, y, k] = profile.encode_xyz(xyz).map(|v| (v * 255.).round() as u8);
            i32::from_be_bytes([k, c, m, y])
        });
    }
    let (profile, perceptual) = handle.data(&c)?.and_then(|d| d.downcast_ref::<(Profile<Vec<u8>>, bool)>())
        .ok_or_else(|| wasmtime::format_err!("invalid BMP transform"))?;
    Ok(bmp_samples(value, kind, store != 0, |v| {
        if store != 0 {
            let xyz = to_xyz(SRGB, v);
            profile.encode_xyz(if *perceptual { perceptual_xyz(xyz) } else { xyz }).unwrap_or(v)
        } else {
            profile.to_xyz(v).map(|xyz| encode_xyz(SRGB, xyz)).unwrap_or(v)
        }
    }))
}

fn sample(table: &[u8], i: usize) -> f64 {
    u16::from_be_bytes([table[2 * i], table[2 * i + 1]]) as f64
}

fn curve(data: &[u8], x: f64, reverse: bool) -> Option<f64> {
    if !data.starts_with(b"curv") {
        return None;
    }
    let n = u32::from_be_bytes(data.get(8..12)?.try_into().ok()?) as usize;
    let table = data.get(12..)?.get(..n.checked_mul(2)?)?;
    let x = x.clamp(0., 1.);
    match n {
        0 => Some(x),
        1 => {
            let gamma = sample(table, 0) / 256.;
            if gamma == 0. {
                return None;
            }
            Some(x.powf(if reverse { 1. / gamma } else { gamma }))
        }
        _ if !reverse => {
            let pos = x * (n - 1) as f64;
            let i = (pos as usize).min(n - 2);
            let a = sample(table, i);
            Some((a + (sample(table, i + 1) - a) * (pos - i as f64)) / 65535.)
        }
        _ => {
            // Invert a monotone sampled curve by bracketing the output and
            // interpolating the two adjacent input positions.
            let y = x * 65535.;
            if y <= sample(table, 0) {
                return Some(0.);
            }
            if y >= sample(table, n - 1) {
                return Some(1.);
            }
            let (mut low, mut high) = (0, n - 1);
            while high - low > 1 {
                let mid = (low + high) / 2;
                if sample(table, mid) < y {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            let a = sample(table, low);
            Some((low as f64 + (y - a) / (sample(table, high) - a)) / (n - 1) as f64)
        }
    }
}

pub(in crate::runtime_cli::archive::image_io) enum Curve<B> {
    Table(B),
    Formula(icc::Parametric),
}

impl<'a> Curve<&'a [u8]> {
    fn parse(data: &'a [u8]) -> Option<Self> {
        if data.starts_with(b"para") {
            return Some(Self::Formula(icc::Parametric::parse(data)?));
        }
        Some(Self::Table(data))
    }

    fn owned(self) -> Curve<Vec<u8>> {
        match self {
            Self::Table(bytes) => Curve::Table(bytes.to_vec()),
            Self::Formula(formula) => Curve::Formula(formula),
        }
    }
}

impl<B: AsRef<[u8]>> Curve<B> {
    fn apply(&self, x: f64, reverse: bool) -> Option<f64> {
        match self {
            Self::Table(bytes) => curve(bytes.as_ref(), x, reverse),
            Self::Formula(formula) => {
                let y = formula.apply(x.clamp(0., 1.) as f32, reverse)?;
                Some(f64::from(y.clamp(0., 1.)))
            }
        }
    }
}

pub(in crate::runtime_cli::archive::image_io) enum Table<B> {
    Legacy(icc::Lut<B>),
    MultiStage(Box<icc::Mab<B>>),
    Floating(icc::Mpet),
}

impl<'a> Table<&'a [u8]> {
    fn parse(bytes: &'a [u8], lab: bool, reverse: bool) -> Option<Self> {
        if bytes.starts_with(if reverse { b"mBA " } else { b"mAB " }) {
            return Some(Self::MultiStage(Box::new(icc::Mab::read(bytes, lab)?)));
        }
        Some(Self::Legacy(icc::Lut::parse(bytes, lab, reverse)?))
    }

    fn owned(self) -> Table<Vec<u8>> {
        match self {
            Self::Legacy(table) => Table::Legacy(table.owned()),
            Self::MultiStage(table) => Table::MultiStage(Box::new(table.owned())),
            Self::Floating(table) => Table::Floating(table),
        }
    }
}

// A scalar call borrows the WasmGC data. A row plan owns only the curves
// and matrix it needs, so the same arithmetic serves both call paths.
pub(in crate::runtime_cli::archive::image_io) enum Profile<B> {
    Gray(Curve<B>),
    Tables(Box<[Table<B>; 2]>),
    Rgb { matrix: Matrix, curves: [Curve<B>; 3] },
}

impl<'a> Profile<&'a [u8]> {
    pub(super) fn parse(data: &'a [u8], id: i32, relative: bool) -> Option<Self> {
        let tags = icc::directory(data)?;
        let get = |key: &[u8; 4]| tags.iter().find(|(k, _)| k == key).map(|(_, body)| *body);
        if id == GRAY {
            return Some(Self::Gray(Curve::parse(get(b"kTRC")?)?));
        }
        let lab = match data.get(20..24)? {
            b"Lab " => true,
            b"XYZ " => false,
            _ => return None,
        };
        if tags.iter().any(|(key, _)| matches!(&key[..3], b"A2B" | b"B2A" | b"D2B" | b"B2D")) {
            let direction = |reverse| {
                let (bytes, floating) = icc::device_table(&tags, reverse, relative)?;
                if floating {
                    Some(Table::Floating(icc::Mpet::profile(bytes, lab)?))
                } else {
                    Table::parse(bytes, lab, reverse)
                }
            };
            return Some(Self::Tables(Box::new([direction(false)?, direction(true)?])));
        }
        if lab { return None; }
        let mut matrix = [[0.; 3]; 3];
        for (j, key) in [b"rXYZ", b"gXYZ", b"bXYZ"].into_iter().enumerate() {
            let column = get(key)?;
            for (i, row) in matrix.iter_mut().enumerate() {
                let offset = 8 + 4 * i;
                row[j] = i32::from_be_bytes(column.get(offset..offset + 4)?.try_into().ok()?)
                    as f64
                    / 65536.;
            }
        }
        Some(Self::Rgb {
            matrix,
            curves: [Curve::parse(get(b"rTRC")?)?, Curve::parse(get(b"gTRC")?)?, Curve::parse(get(b"bTRC")?)?],
        })
    }

    pub(super) fn owned(self) -> Profile<Vec<u8>> {
        match self {
            Self::Tables(pair) => Profile::Tables(Box::new((*pair).map(Table::owned))),
            Self::Gray(trc) => Profile::Gray(trc.owned()),
            Self::Rgb { matrix, curves } => Profile::Rgb {
                matrix,
                curves: curves.map(Curve::owned),
            },
        }
    }
}
impl<B: AsRef<[u8]>> Profile<B> {
    pub(super) fn to_xyz(&self, v: Triple) -> Option<Triple> {
        match self {
            Self::Tables(pair) => Some(match &pair[0] {
                Table::Legacy(t) => t.to_xyz(v),
                Table::MultiStage(t) => t.to_xyz(v),
                Table::Floating(t) => t.to_xyz(v),
            }),
            Self::Gray(trc) => {
                let y = trc.apply(v[0], false)?;
                Some([0.9642 * y, y, 0.8249 * y])
            }
            Self::Rgb { matrix, curves } => {
                let mut rgb = v;
                for i in 0..3 {
                    rgb[i] = curves[i].apply(rgb[i], false)?;
                }
                Some(multiply(*matrix, rgb))
            }
        }
    }
    pub(super) fn encode_xyz(&self, xyz: Triple) -> Option<Triple> {
        match self {
            Self::Tables(pair) => Some(match &pair[1] {
                Table::Legacy(t) => t.encode_xyz(xyz),
                Table::MultiStage(t) => t.encode_xyz(xyz),
                Table::Floating(t) => t.encode_xyz(xyz),
            }),
            Self::Gray(trc) => Some([trc.apply(xyz[1], true)?; 3]),
            Self::Rgb { matrix, curves } => {
                let inv = inverse(*matrix);
                if !inv.iter().flatten().all(|x| x.is_finite()) {
                    return None;
                }
                let mut rgb = multiply(inv, xyz);
                for i in 0..3 {
                    rgb[i] = curves[i].apply(rgb[i], true)?;
                }
                Some(rgb)
            }
        }
    }
}

fn transform(data: &[u8], src: i32, dst: i32, reverse: bool, v: Triple) -> Option<Triple> {
    let id = if reverse { dst } else { src };
    if matches!(id, XYZ | PHOTO_YCC) {
        return Some(convert(src, dst, v));
    }
    let profile = Profile::parse(data, id, src == XYZ || dst == XYZ)?;
    if reverse {
        // ComponentColorModel has already computed the 16-bit luminance.
        let xyz = if src == GRAY {
            [0., v[0], 0.]
        } else {
            to_xyz(src, v)
        };
        let perceptual = src == SRGB && data[8] == 4 && matches!(profile, Profile::Tables(_));
        profile.encode_xyz(if perceptual { perceptual_xyz(xyz) } else { xyz })
    } else {
        Some(encode_xyz(dst, profile.to_xyz(v)?))
    }
}
#[allow(clippy::too_many_arguments)]
pub(in crate::runtime_cli::archive::image_io) fn color<T>(
    mut caller: Caller<'_, T>,
    profile: Option<GuestArray>,
    src: i32,
    dst: i32,
    reverse: i32,
    a: f32,
    b: f32,
    c: f32,
) -> Result<(f32, f32, f32, i32)> {
    let Some(profile) = profile else {
        let (x, y, z) = super::color(src, dst, a, b, c);
        return Ok((x, y, z, 1));
    };
    let len = profile.len(&caller)? as usize;
    let v = input_samples(src, [a, b, c]);
    let result = profile.with_i8_range(&mut caller, 0, len, |bytes| {
        transform(bytes, src, dst, reverse != 0, v)
    })?;
    let Some(values) = result else {
        return Ok((0., 0., 0., 0));
    };
    let [x, y, z] = output_samples(dst, values);
    Ok((x, y, z, 1))
}

pub(in crate::runtime_cli::archive::image_io) fn cmyk_color<T>(
    mut caller: Caller<'_, T>,
    profile: GuestArray,
    endpoint: i32,
    reverse: i32,
    input: GuestArray,
) -> Result<Option<GuestArray>> {
    let mut values = [0f32; 4];
    let count = if reverse != 0 { 3 } else { 4 };
    input.copy_f32_range_to_slice(&mut caller, 0, &mut values[..count])?;
    let size = profile.len(&caller)? as usize;
    let Some(result) = profile.with_i8_range(&mut caller, 0, size, |data| {
        let Some(table) = icc::Cmyk::direction(data, endpoint != SRGB, reverse != 0).ok()? else {
            // An empty result denotes an unavailable transform. Null remains
            // reserved for invalid profile data in the guest ABI.
            return Some(([0.; 4], 0));
        };
        if reverse != 0 {
            let xyz = to_xyz(endpoint, input_samples(endpoint, [values[0], values[1], values[2]]));
            let xyz = if data[8] == 4 && endpoint == SRGB { perceptual_xyz(xyz) } else { xyz };
            Some((table.encode_xyz(xyz).map(|v| (v * 65535.).round() as f32 / 65535.), 4))
        } else {
            let inks = values.map(|x| ((x * 65535. + 0.5) as i32 as u16) as f64 / 65535.);
            let xyz = table.to_xyz(inks);
            let [a, b, c] = output_samples(endpoint, encode_xyz(endpoint, xyz));
            Some(([a, b, c, 0.], 3))
        }
    })? else { return Ok(None) };
    let (result, n) = result;
    let ty = input.ty(&caller)?;
    let pre = ArrayRefPre::new(&mut caller, ty);
    let out = ArrayRef::new(&mut caller, &pre, &Val::F32(0), n as u32)?;
    out.copy_f32_range_from_slice(&mut caller, 0, &result[..n])?;
    Ok(Some(out))
}
