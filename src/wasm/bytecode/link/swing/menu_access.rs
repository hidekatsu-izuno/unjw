//! The same Rust menu path operations serve clicks and AccessibleSelection.
use super::*;
use crate::java::classfile::swing::{
    accessible::BASE_CONTEXT,
    component::{MENU_ITEM, POPUP_MENU},
    menu::*,
    root::MENU as BAR,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
) -> Result<Body> {
    let key = m.name.as_str();
    let op = match key {
        "doClick" => 0,
        "getAccessibleSelectionCount" => 1,
        "getAccessibleSelection" if m.descriptor.starts_with("()") => {
            return Ok(Body::new(vec![], vec![LocalGet(0), End]));
        }
        "getAccessibleSelection" => 2,
        "isAccessibleChildSelected" => 3,
        "addAccessibleSelection" => 4,
        "removeAccessibleSelection" => 5,
        "clearAccessibleSelection" => 6,
        "getAccessibleChildrenCount" => 7,
        "getAccessibleChild" => 8,
        "selectAllAccessibleSelection" => return Ok(Body::new(vec![], vec![End])),
        _ => bail!("invalid accessible menu method {m:?}"),
    };
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let bar = owner == BAR;
    let tmp = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let path = l.classes.load(MENU_PATH)?;
    if op == 0 {
        c.push(LocalGet(0));
    } else {
        field(
            class,
            read_slot(
                l,
                class,
                m,
                BASE_CONTEXT,
                "component",
                "Ljavax/swing/JComponent;",
            )?,
            0,
            &mut c,
        );
    }
    c.extend([
        LocalSet(tmp),
        I32Const(9),
        l.new_array(array),
        LocalSet(tmp + 1),
    ]);
    for i in 0..9 {
        c.extend([LocalGet(tmp + 1), cast(array), I32Const(i)]);
        match i {
            0 => c.push(LocalGet(tmp)),
            1 => c.push(Call(l.call(
                class,
                &method(
                    MENUS,
                    "defaultManager",
                    "()Ljavax/swing/MenuSelectionManager;",
                ),
                false,
            )?)),
            2 if bar => c.extend([
                LocalGet(tmp),
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            BAR,
                            "getSelectionModel",
                            "()Ljavax/swing/SingleSelectionModel;",
                        ),
                        false,
                    )?
                    .0,
                ),
            ]),
            2 => c.push(RefNull(NULL_REF)),
            8 => c.extend([I32Const(0), l.new_array(path)]),
            _ => {
                let ty = [
                    BAR,
                    SUBMENU,
                    POPUP_MENU,
                    MENU_ITEM,
                    "javax/accessibility/Accessible",
                ][(i - 3) as usize];
                let id = l.classes.load(ty)?;
                c.push(Call(l.class_mirror(id).1));
            }
        }
        c.push(ArraySet(array));
    }
    c.extend([
        LocalGet(tmp + 1),
        cast(array),
        I32Const(op),
        if tmp == 2 { LocalGet(1) } else { I32Const(0) },
    ]);
    let model = "javax/swing/SingleSelectionModel";
    for (ty, k, d) in [
        ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
        (SUBMENU, "getPopupMenu", GET_POPUP),
        (POPUP_MENU, "getInvoker", "()Ljava/awt/Component;"),
        ("java/awt/Component", "getParent", "()Ljava/awt/Container;"),
        (SUBMENU, "getMenuComponents", "()[Ljava/awt/Component;"),
        if bar {
            (BAR, "getMenu", "(I)Ljavax/swing/JMenu;")
        } else {
            (SUBMENU, "getItem", "(I)Ljavax/swing/JMenuItem;")
        },
        (
            owner,
            if bar { "getMenuCount" } else { "getItemCount" },
            "()I",
        ),
        (MENUS, "getSelectedPath", GET_MENU),
        (MENUS, "setSelectedPath", SET_MENU),
        (model, "getSelectedIndex", "()I"),
        (model, "setSelectedIndex", "(I)V"),
        (BAR, "isSelected", "()Z"),
        (BAR, "getComponentAtIndex", "(I)Ljava/awt/Component;"),
    ] {
        c.push(RefFunc(
            l.virtual_call(class, &method(ty, k, d), ty == model)?.0,
        ));
    }
    c.push(Call(l.import(Import::SwingMenuAccess)));
    match op {
        2 | 8 => c.extend([LocalSet(tmp), Drop, LocalGet(tmp)]),
        1 | 3 | 7 => c.push(Drop),
        _ => c.extend([Drop, Drop]),
    }
    c.push(End);
    Ok(Body::new(vec![PAYLOAD, PAYLOAD], c))
}
