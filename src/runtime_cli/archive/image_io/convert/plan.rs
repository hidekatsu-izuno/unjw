//! ColorConvertOp snapshot. Resolve profile identity and parse edited
//! matrix/TRC data once per filter call, outside the scanline loop.
use crate::runtime_cli::archive::object::RootedGcExt as _;
use super::*;
use profile::Profile;
use std::sync::Arc;

struct Space {
    id: i32,
    profile: Option<Profile<Vec<u8>>>,
}
struct Plan {
    source: Layout,
    target: Layout,
    path: Vec<Space>,
}
impl Plan {
    fn convert(&self, mut v: Triple) -> Option<Triple> {
        for pair in self.path.windows(2) {
            let (src, dst) = (&pair[0], &pair[1]);
            let xyz = match &src.profile {
                Some(p) => p.to_xyz(v)?,
                None => to_xyz(src.id, v),
            };
            let xyz = connect(src.id, dst.id, xyz);
            v = match &dst.profile {
                Some(p) => p.encode_xyz(xyz)?,
                None => encode_xyz(dst.id, xyz),
            };
        }
        Some(v)
    }
}

pub(in crate::runtime_cli::archive::image_io) fn link<T: 'static>(
    linker: &mut Linker<T>,
) -> Result<()> {
    linker.func_wrap(MODULE, Import::ImageIccPlan.name(), prepare::<T>)?;
    linker.func_wrap(MODULE, Import::ImageIccRow.name(), row::<T>)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn prepare<T>(
    mut c: Caller<'_, T>,
    src_sizes: GuestArray,
    dst_sizes: GuestArray,
    ids: GuestArray,
    profiles: GuestArray,
    src: i32,
    dst: i32,
    flags: i32,
) -> Result<Option<Rooted<ExternRef>>> {
    let Some(source) = Layout::read(&mut c, src_sizes, src, flags)? else {
        return Ok(None);
    };
    let Some(target) = Layout::read(&mut c, dst_sizes, dst, flags >> 2)? else {
        return Ok(None);
    };
    let count = ids.len(&c)?;
    if profiles.len(&c)? != count + 2 {
        return Ok(None);
    }
    let mut path: Vec<Space> = Vec::new();
    let mut relative = false;
    let mut previous: Option<GuestArray> = None;
    for i in 0..count + 2 {
        let id = if i == 0 {
            src
        } else if i == count + 1 {
            dst
        } else {
            let Val::I32(id) = ids.get(&mut c, i - 1)? else {
                return Ok(None);
            };
            id
        };
        if !matches!(id, SRGB | GRAY | LINEAR | XYZ | PHOTO_YCC) {
            return Ok(None);
        }
        let value = profiles.get(&mut c, i)?;
        let Val::AnyRef(reference) = value else {
            return Ok(None);
        };
        let data = match reference {
            Some(r) => Some(r.unwrap_rooted_array(&mut c)?),
            None => None,
        };
        // An auto-created image and the last explicit profile normally
        // reference the same object. Do not run that transform twice.
        if path.last().is_some_and(|last| last.id == id)
            && match (&previous, &data) {
                (None, None) => true,
                (Some(a), Some(b)) => Rooted::ref_eq(&c, a, b)?,
                _ => false,
            }
        {
            continue;
        }
        let profile = if let Some(bytes) = &data
            && !matches!(id, XYZ | PHOTO_YCC)
        {
            let len = bytes.len(&c)? as usize;
            let Some(p) = bytes.with_i8_range(&mut c, 0, len, |raw| {
                // ColorConvertOp chooses the intent for the chain from its first profile.
                if i == 0 {
                    relative = raw.get(12..16) == Some(b"prtr");
                }
                Profile::parse(raw, id, relative).map(Profile::owned)
            })?
            else {
                return Ok(None);
            };
            Some(p)
        } else {
            None
        };
        previous = data;
        path.push(Space { id, profile });
    }
    Ok(Some(ExternRef::new(
        &mut c,
        Arc::new(Plan {
            source,
            target,
            path,
        }),
    )?))
}

fn row<T>(
    c: Caller<'_, T>,
    input: GuestArray,
    output: GuestArray,
    handle: Rooted<ExternRef>,
) -> Result<i32> {
    let Some(plan) = handle
        .data(&c)?
        .and_then(|d| d.downcast_ref::<Arc<Plan>>())
        .cloned()
    else {
        return Ok(0);
    };
    let rgba8 = |layout: Layout| layout.colors == 3 && layout.n == 4 && layout.max == [255.; 4];
    let packed_curve = plan.path.len() == 2
        && rgba8(plan.source)
        && rgba8(plan.target)
        && plan.path.iter().all(|s| matches!(s.id, SRGB | LINEAR));
    apply(
        c,
        input,
        output,
        plan.source,
        plan.target,
        packed_curve,
        |v| plan.convert(v),
    )
}
