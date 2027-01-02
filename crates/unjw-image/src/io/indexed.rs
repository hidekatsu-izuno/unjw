//! A palette is transferred once as an independently owned guest array.
use super::*;
use unjw::wasm::archive_runtime::image_storage::{
    PALETTE_GRAY, PALETTE_START, PALETTE_TRANSPARENCY, PALETTE_TRANSPARENT,
};

#[derive(Default)]
pub(super) struct Output {
    pub table: Option<GuestArray>,
}

impl Output {
    // ICC metadata and indexed palettes are mutually exclusive.
    pub fn profile<T>(&mut self, c: &mut Caller<'_, T>, template: GuestArray, data: &[u8]) -> Result<()> {
        let ty = template.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let array = ArrayRef::new(&mut *c, &pre, &Val::I32(0), (data.len() / 4) as u32)?;
        let mut words = [0; 1024];
        for (i, chunk) in data.chunks(4096).enumerate() {
            for (word, bytes) in words.iter_mut().zip(chunk.chunks_exact(4)) {
                *word = i32::from_be_bytes(bytes.try_into().unwrap());
            }
            array.copy_i32_range_from_slice(&mut *c, (i * 1024) as u32, &words[..chunk.len()/4])?;
        }
        self.table = Some(array);
        Ok(())
    }


    pub fn set<T>(
        &mut self,
        c: &mut Caller<'_, T>,
        template: GuestArray,
        colors: &[i32],
    ) -> Result<()> {
        if colors.is_empty() {
            return Ok(());
        }
        let len = colors.len() + PALETTE_START as usize;
        let ty = template.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let table = ArrayRef::new(&mut *c, &pre, &Val::I32(0), len as u32)?;
        let mut header = [0; PALETTE_START as usize];
        let mut transparency = 1;
        let mut transparent = -1;
        for (i, &argb) in colors.iter().enumerate() {
            match (argb as u32) >> 24 {
                255 => {}
                0 => {
                    transparency = transparency.max(2);
                    if transparent < 0 {
                        transparent = i as i32;
                    }
                }
                _ => transparency = 3,
            }
        }
        header[PALETTE_TRANSPARENCY as usize] = transparency;
        header[PALETTE_TRANSPARENT as usize] = transparent;
        header[PALETTE_GRAY as usize] = i32::from(
            transparency == 1
                && colors.iter().all(|rgb| {
                    let [_, r, g, b] = rgb.to_be_bytes();
                    r == g && g == b
                }),
        );
        table.copy_i32_range_from_slice(&mut *c, 0, &header)?;
        table.copy_i32_range_from_slice(&mut *c, PALETTE_START as u32, colors)?;
        self.table = Some(table);
        Ok(())
    }
}

pub(super) fn colors<T>(c: &mut Caller<'_, T>, table: Option<GuestArray>) -> Result<Vec<i32>> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    let n = table.len(&*c)? as i32 - PALETTE_START;
    if !(1..=256).contains(&n) {
        return Ok(Vec::new());
    }
    let mut colors = vec![0; n as usize];
    table.copy_i32_range_to_slice(&mut *c, PALETTE_START as u32, &mut colors)?;
    Ok(colors)
}
