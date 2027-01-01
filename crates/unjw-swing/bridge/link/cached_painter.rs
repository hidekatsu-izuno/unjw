#![allow(unused_macros)]
//! Caches and callback targets live in the guest heap. Drawing uses AWT.
use super::synth::ops;
use super::*;
use unjw_swing::api::{cached_painter as cp, nimbus::effect};
const EMPTY: BlockType = BlockType::Empty;
const OBJ: BlockType = BlockType::Result(PAYLOAD);
const IMAGE: &str = "java/awt/Image";
const GRAPHICS: &str = "java/awt/Graphics";
const CONFIG: &str = "java/awt/GraphicsConfiguration";
const DIM: &str = "(Ljava/awt/image/ImageObserver;)I";
const HASH: &str = "java/util/HashMap";
const DRAW: &str = "(Ljava/awt/Image;IILjava/awt/image/ImageObserver;)Z";
mod cache;
mod nine;
mod painter;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if n == cp::EFFECT {
        if k == "getArrayCache" {
            locals.push(PAYLOAD);
            let slot = global!("cache", cp::EFFECT_CACHE);
            c.extend([GlobalGet(slot), RefIsNull, If(EMPTY)]);
            make!(effect::CACHE, 0);
            c.extend([GlobalSet(slot), End, GlobalGet(slot)]);
        }
    } else if matches!(n, cp::CACHE | cp::ENTRY) {
        return cache::bind(l, class, m);
    } else if k == "createImage" {
        let buffered = "java/awt/image/BufferedImage";
        let ty = l.allocate(class, buffered)?;
        let init = l
            .construct(class, &method(buffered, "<init>", "(III)V"), ty, ty)?
            .context("cached image")?;
        locals.push(PAYLOAD);
        c.extend([
            LocalGet(4),
            RefIsNull,
            If(OBJ),
            l.new_object(ty),
            LocalTee(6),
            LocalGet(2),
            LocalGet(3),
            I32Const(if n == cp::NINE { 2 } else { 1 }),
            Call(init),
            LocalGet(6),
            Else,
            LocalGet(4),
            LocalGet(2),
            LocalGet(3),
        ]);
        if n == cp::NINE {
            c.extend([
                I32Const(3),
                call!(
                    CONFIG,
                    "createCompatibleImage",
                    "(III)Ljava/awt/image/BufferedImage;"
                ),
            ]);
        } else {
            c.push(call!(
                CONFIG,
                "createCompatibleVolatileImage",
                "(II)Ljava/awt/image/VolatileImage;"
            ));
        }
        c.push(End);
    } else if n == cp::NINE {
        return nine::bind(l, class, m);
    } else {
        return painter::bind(l, class, m);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
