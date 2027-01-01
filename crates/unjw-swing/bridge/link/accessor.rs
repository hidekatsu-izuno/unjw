//! Register bridges as their owning package initializes. Reading an unset
//! bridge triggers initialization of the owner and then rereads the field.
use super::*;
use unjw_swing::api::{
    accessor as a, caret as ca,
    laf::{DEFAULTS, TEXT_DELEGATE},
    text::TEXT_COMPONENT as TEXT,
    text_keys as keys,
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const BOOL: &str = "java/lang/Boolean";
const BOX: &str = "(Z)Ljava/lang/Boolean;";
const TL: &str = "java/lang/ThreadLocal";
mod location;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! global {
        ($key:expr,$d:expr,$write:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: a::ACCESS.into(),
                    name: $key.into(),
                    descriptor: $d.into(),
                },
                true,
                $write,
            )?
            .index
        };
    }
    if n != a::ACCESS && k != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    match (n, k) {
        (_, "<clinit>") => {
            locals.push(PAYLOAD);
            let name = match n {
                TEXT => a::TEXT_IMPL,
                DEFAULTS => a::BUNDLE_IMPL,
                _ => TL,
            };
            let id = l.allocate(class, name)?;
            let init = l
                .construct(class, &method(name, "<init>", "()V"), id, id)?
                .context("accessor constructor")?;
            c.extend([
                Call(l.initialize(id)),
                l.new_object(id),
                LocalTee(0),
                Call(init),
            ]);
            if n == a::ACCESS {
                c.extend([LocalGet(0), GlobalSet(global!("tlObj", a::THREAD, true))]);
            } else {
                let access = l.classes.load(a::ACCESS)?;
                let (key, d) = if n == TEXT {
                    ("setJTextComponentAccessor", a::TEXT_REF)
                } else {
                    ("setUIDefaultsAccessor", a::BUNDLE_REF)
                };
                c.extend([
                    Call(l.initialize(access)),
                    LocalGet(0),
                    stat!(a::ACCESS, key, &format!("({d})V")),
                ]);
            }
        }
        (a::ACCESS, "setAllowHTMLObject") => c.extend([
            GlobalGet(global!("tlObj", a::THREAD, false)),
            LocalGet(0),
            call!(TL, "set", "(Ljava/lang/Object;)V"),
        ]),
        (a::ACCESS, "getAllowHTMLObject") => {
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(global!("tlObj", a::THREAD, false)),
                call!(TL, "get", "()Ljava/lang/Object;"),
                LocalTee(0),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                I32Const(1),
                stat!(BOOL, "valueOf", BOX),
                Else,
                LocalGet(0),
                End,
            ]);
        }
        (a::ACCESS, _) => {
            let field = &k[3..];
            let write = k.starts_with("set");
            let (owner, d) = if field == "JTextComponentAccessor" {
                (TEXT, a::TEXT_REF)
            } else {
                (DEFAULTS, a::BUNDLE_REF)
            };
            let idx = global!(field, d, write);
            if write {
                c.extend([LocalGet(0), GlobalSet(idx)]);
            } else {
                let ty = l.classes.load(owner)?;
                c.extend([
                    GlobalGet(idx),
                    RefIsNull,
                    If(E),
                    Call(l.initialize(ty)),
                    End,
                    GlobalGet(idx),
                ]);
            }
        }
        (_, "<init>") => {}
        (a::BUNDLE_IMPL, "addInternalBundle") => c.extend([
            LocalGet(1),
            LocalGet(2),
            call!(DEFAULTS, k, "(Ljava/lang/String;)V"),
        ]),
        (a::TEXT_IMPL, "dropLocationForPoint") => {
            c.extend([LocalGet(1), LocalGet(2), call!(TEXT, k, a::DROP_AT)])
        }
        (a::TEXT_IMPL, "setDropLocation") => c.extend([
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            call!(TEXT, k, a::APPLY),
        ]),
        (TEXT, "dropLocationForPoint") => {
            let bias = unjw_swing::api::jlist::BIAS;
            let bias_type = l.classes.load(bias)?;
            let forward = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: bias.into(),
                        name: "Forward".into(),
                        descriptor: ca::BIAS_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            let array = l.classes.load("[Ljavax/swing/text/Position$Bias;")?;
            let ty = l.allocate(class, keys::LOCATION)?;
            let init = l
                .construct(
                    class,
                    &method(keys::LOCATION, "<init>", keys::DROP_INIT),
                    ty,
                    ty,
                )?
                .context("text drop location")?;
            locals.extend([PAYLOAD, I, PAYLOAD, PAYLOAD]);
            c.extend([I32Const(1),l.new_array(array),LocalSet(2),LocalGet(0),call!(TEXT,"getUI","()Ljavax/swing/plaf/TextUI;"),LocalGet(0),LocalGet(1),LocalGet(2),call!(TEXT_DELEGATE,"viewToModel","(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;[Ljavax/swing/text/Position$Bias;)I"),LocalSet(3),LocalGet(2),cast(array),I32Const(0),ArrayGet(array),LocalTee(4),RefIsNull,If(E),Call(l.initialize(bias_type)),GlobalGet(forward),LocalSet(4),End,l.new_object(ty),LocalTee(5),LocalGet(1),LocalGet(3),LocalGet(4),Call(init),LocalGet(5)]);
        }
        (TEXT, "setDropLocation") => return location::apply(l, class, m, c),
        _ => bail!("unknown Swing accessor {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
