//! During traversal and activation, focus follows the selected toggle if
//! the group still contains a visible, displayable, enabled focus target.
use super::*;
use unjw_swing::api::component::SWITCH;
const ENUM: &str = "java/util/Enumeration";
const COMP: &str = "java/awt/Component";
const E: BlockType = BlockType::Empty;
const MODEL: &str = "()Ljavax/swing/ButtonModel;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    nonnull(1, l, &mut c);
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($n, $k, $d), matches!($n, ENUM | BUTTON_API))?
                    .0,
            )
        };
    }
    let model = call!(ABSTRACT_BUTTON, "getModel", MODEL);
    let selected = call!(GROUP, "isSelected", "(Ljavax/swing/ButtonModel;)Z");
    let toggle = l.classes.load(SWITCH)?;
    c.extend([
        LocalGet(0),
        LocalSet(2),
        Block(E),
        LocalGet(1),
        call!("java/lang/Enum", "name", "()Ljava/lang/String;"),
        LocalTee(3),
        Call(
            l.string_literal(&"TRAVERSAL".encode_utf16().collect::<Vec<_>>())
                .1,
        ),
        call!("java/lang/String", "startsWith", "(Ljava/lang/String;)Z"),
        LocalGet(3),
        Call(
            l.string_literal(&"ACTIVATION".encode_utf16().collect::<Vec<_>>())
                .1,
        ),
        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
        I32Or,
        I32Eqz,
        BrIf(0),
        LocalGet(0),
        model.clone(),
        LocalTee(3),
        RefIsNull,
        BrIf(0),
        LocalGet(3),
        call!(BUTTON_API, "getGroup", "()Ljavax/swing/ButtonGroup;"),
        LocalTee(4),
        RefIsNull,
        BrIf(0),
        LocalGet(4),
        call!(GROUP, "getSelection", MODEL),
        RefIsNull,
        BrIf(0),
        LocalGet(4),
        LocalGet(3),
        selected.clone(),
        BrIf(0),
        LocalGet(4),
        call!(GROUP, "getElements", "()Ljava/util/Enumeration;"),
        LocalSet(5),
        Loop(E),
        LocalGet(5),
        call!(ENUM, "hasMoreElements", "()Z"),
        I32Eqz,
        BrIf(1),
        LocalGet(4),
        LocalGet(5),
        call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
        LocalTee(6),
        model,
        selected,
        I32Eqz,
        BrIf(0),
        LocalGet(6),
        RefTestNonNull(HeapType::Concrete(toggle)),
        I32Eqz,
        BrIf(1),
    ]);
    for k in ["isVisible", "isDisplayable", "isEnabled", "isFocusable"] {
        c.extend([LocalGet(6), call!(COMP, k, "()Z"), I32Eqz, BrIf(1)]);
    }
    c.extend([
        LocalGet(6),
        LocalSet(2),
        End,
        End,
        LocalGet(2),
        LocalGet(1),
        Call(
            l.special_call(
                class,
                &method(ABSTRACT_BUTTON, &m.name, &m.descriptor),
                false,
            )?
            .0,
        ),
        End,
    ]);
    Ok(Body::new([PAYLOAD; 5], c))
}
