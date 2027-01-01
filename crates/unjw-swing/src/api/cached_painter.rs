//! Image caching and nine-slice painting shared by Swing look and feels.
use super::*;
pub const MULTI: &str = "javax/swing/internal/CachedPainter$PainterMultiResolutionCachedImage";
pub const MULTI_CTOR: &str = "(Ljavax/swing/internal/CachedPainter;II)V";
pub const PARAMS: &str = "(Ljava/awt/Component;[Ljava/lang/Object;)V";
pub const RASTER: &str = "(Ljava/awt/Component;IIII[Ljava/lang/Object;)Ljava/awt/Image;";
pub const PAINTER_TYPE: &str = "Ljavax/swing/internal/CachedPainter;";
pub const COMPONENT: &str = "Ljava/awt/Component;";
pub const BASE: &str = "()Ljava/awt/Image;";
pub const VARIANT: &str = "(DD)Ljava/awt/Image;";
pub const PAINTER: &str = "javax/swing/internal/CachedPainter";
pub const CACHE: &str = "javax/swing/internal/ImageCache";
pub const CACHE_TYPE: &str = "Ljavax/swing/internal/ImageCache;";
pub const ENTRY: &str = "javax/swing/internal/ImageCache$Entry";
pub const NINE: &str = "javax/swing/internal/plaf/synth/Paint9Painter";
pub const MODE: &str = "javax/swing/internal/plaf/synth/Paint9Painter$PaintType";
pub const EFFECT: &str = "javax/swing/plaf/nimbus/Effect";
pub const EFFECT_CACHE: &str = "Ljavax/swing/plaf/nimbus/Effect$ArrayCache;";
pub const CLASS_CACHE: &str = "()Ljavax/swing/internal/ImageCache;";
pub const ARGS: &str = "[Ljava/lang/Object;";
pub const CONFIG: &str = "Ljava/awt/GraphicsConfiguration;";
pub const IMAGE: &str = "Ljava/awt/Image;";
pub const LIST: &str = "Ljava/util/LinkedList;";
pub const MAP: &str = "Ljava/util/HashMap;";
pub const GET: &str =
    "(Ljava/lang/Object;Ljava/awt/GraphicsConfiguration;II[Ljava/lang/Object;)Ljava/awt/Image;";
pub const SET: &str =
    "(Ljava/lang/Object;Ljava/awt/GraphicsConfiguration;II[Ljava/lang/Object;Ljava/awt/Image;)V";
pub const FIND: &str = "(Ljava/awt/GraphicsConfiguration;II[Ljava/lang/Object;)Ljavax/swing/internal/ImageCache$Entry;";
pub const NEW_ENTRY: &str = "(Ljava/awt/GraphicsConfiguration;II[Ljava/lang/Object;)V";
pub const SAME: &str = "(Ljava/awt/GraphicsConfiguration;II[Ljava/lang/Object;)Z";
pub const PAINT: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;IIII[Ljava/lang/Object;)V";
pub const TO_IMAGE: &str =
    "(Ljava/awt/Component;Ljava/awt/Image;Ljava/awt/Graphics;II[Ljava/lang/Object;)V";
pub const DRAW: &str =
    "(Ljava/awt/Component;Ljava/awt/Graphics;IIIILjava/awt/Image;[Ljava/lang/Object;)V";
pub const CREATE: &str =
    "(Ljava/awt/Component;IILjava/awt/GraphicsConfiguration;[Ljava/lang/Object;)Ljava/awt/Image;";
pub const PAINT9: &str = "(Ljava/awt/Component;Ljava/awt/Graphics;IIIILjava/awt/Image;Ljava/awt/Insets;Ljava/awt/Insets;Ljavax/swing/internal/plaf/synth/Paint9Painter$PaintType;I)V";
pub const DRAW9: &str = "(Ljava/awt/Graphics;IIIILjava/awt/Image;Ljava/awt/Insets;Ljava/awt/Insets;Ljavax/swing/internal/plaf/synth/Paint9Painter$PaintType;I)V";
pub const VALID: &str = "(Ljava/awt/Image;)Z";
pub fn binding(n: &str) -> bool {
    matches!(n, MULTI | PAINTER | CACHE | ENTRY | NINE | EFFECT)
}
pub(crate) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    match n {
        CACHE => {
            f.declare_field(PRIVATE, "maxCount", "I");
            f.declare_field(PRIVATE | FINAL, "entries", LIST);
            f.declare_method(a, "<init>", "(I)V");
            f.declare_method(NATIVE, "setMaxCount", "(I)V");
            f.declare_method(a, "flush", "()V");
            f.declare_method(a, "getImage", GET);
            f.declare_method(a, "setImage", SET);
            f.declare_method(PRIVATE | NATIVE, "getEntry", FIND);
        }
        ENTRY => {
            f.access = FINAL;
            for (key, d) in [("w", "I"), ("h", "I"), ("config", CONFIG), ("args", ARGS)] {
                f.declare_field(FINAL, key, d);
            }
            f.declare_field(0, "image", IMAGE);
            f.declare_method(NATIVE, "<init>", NEW_ENTRY);
            f.declare_method(NATIVE, "equals", SAME);
        }
        MULTI => {
            f.access = 0;
            f.super_class = Some("java/awt/image/AbstractMultiResolutionImage".into());
            f.declare_field(FINAL | SYNTHETIC, "this$0", PAINTER_TYPE);
            f.declare_field(PRIVATE | FINAL, "baseWidth", "I");
            f.declare_field(PRIVATE | FINAL, "baseHeight", "I");
            f.declare_field(PRIVATE, "component", COMPONENT);
            f.declare_field(PRIVATE, "args", ARGS);
            f.declare_method(a, "<init>", MULTI_CTOR);
            f.declare_method(a, "setParams", PARAMS);
            for key in ["getWidth", "getHeight"] {
                f.declare_method(a, key, "(Ljava/awt/image/ImageObserver;)I");
            }
            f.declare_method(a, "getResolutionVariant", VARIANT);
            f.declare_method(a, "getResolutionVariants", "()Ljava/util/List;");
            f.declare_method(p, "getBaseImage", BASE);
        }
        PAINTER => {
            f.declare_field(PRIVATE | STATIC | FINAL, "rasters", CACHE_TYPE);
            f.declare_method(NATIVE, "getImage", RASTER);
            f.access |= ABSTRACT;
            f.declare_field(PRIVATE | STATIC | FINAL, "cacheMap", MAP);
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(a, "<init>", "(I)V");
            f.declare_method(PRIVATE | NATIVE, "getCache", CLASS_CACHE);
            f.declare_method(a | VARARGS, "paint", PAINT);
            f.declare_method(PROTECTED | ABSTRACT, "paintToImage", TO_IMAGE);
            f.declare_method(p, "paintImage", DRAW);
            f.declare_method(p, "createImage", CREATE);
            f.declare_method(p, "flush", "()V");
        }
        NINE => {
            f.super_class = Some(PAINTER.into());
            for (bit, key) in [
                "TOP_LEFT",
                "TOP",
                "TOP_RIGHT",
                "LEFT",
                "CENTER",
                "RIGHT",
                "BOTTOM_RIGHT",
                "BOTTOM",
                "BOTTOM_LEFT",
                "ALL",
            ]
            .into_iter()
            .enumerate()
            {
                let id = f.literal(Literal::Integer(1 << bit));
                f.declare_field(PUBLIC | STATIC | FINAL, &format!("PAINT_{key}"), "I");
                f.fields.last_mut().unwrap().constant = Some(id);
            }
            f.declare_method(a | STATIC, "validImage", VALID);
            f.declare_method(a, "<init>", "(I)V");
            f.declare_method(a, "paint", PAINT9);
            f.declare_method(p, "paintToImage", TO_IMAGE);
            f.declare_method(p, "paint9", DRAW9);
            f.declare_method(p, "createImage", CREATE);
        }
        EFFECT => {
            f.access = ABSTRACT;
            f.declare_field(PRIVATE | STATIC, "cache", EFFECT_CACHE);
            f.declare_method(NATIVE, "<init>", "()V");
            f.declare_method(
                p | STATIC,
                "getArrayCache",
                "()Ljavax/swing/plaf/nimbus/Effect$ArrayCache;",
            );
            f.declare_method(
                ABSTRACT,
                "getEffectType",
                "()Ljavax/swing/plaf/nimbus/Effect$EffectType;",
            );
            f.declare_method(ABSTRACT, "getOpacity", "()F");
            f.declare_method(ABSTRACT,"applyEffect","(Ljava/awt/image/BufferedImage;Ljava/awt/image/BufferedImage;II)Ljava/awt/image/BufferedImage;");
        }
        _ => unreachable!(),
    }
}
