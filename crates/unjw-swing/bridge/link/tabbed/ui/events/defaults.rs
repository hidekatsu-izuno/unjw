//! Look up user-supplied properties before using defaults from the theme.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let basic = [
        ("highlight", "light", 0xc0c0c0),
        ("lightHighlight", "highlight", 0xffffff),
        ("shadow", "shadow", 0xb8cfe5),
        ("darkShadow", "darkShadow", 0x7a8a99),
        ("focus", "focus", 0x6382bf),
    ];
    let metal = [
        ("tabAreaBackground", "tabAreaBackground", 0xeeeeee),
        ("selectColor", "selected", 0xc8ddf2),
        ("selectHighlight", "selectHighlight", 0xffffff),
    ];
    if k == "uninstallDefaults" {
        for (key, _, _) in basic {
            put!(key, spec::COLOR, RefNull(NULL_REF));
        }
        for key in [
            "tabInsets",
            "selectedTabPadInsets",
            "tabAreaInsets",
            "contentBorderInsets",
        ] {
            put!(key, spec::INSETS, RefNull(NULL_REF));
        }
    } else {
        locals.extend([PAYLOAD, ValType::I32]);
        if n == METAL {
            c.extend([LocalGet(0), base!(k, "()V")]);
        } else {
            pane!();
            c.extend([lit!("TabbedPane.background"),lit!("TabbedPane.foreground"),lit!("TabbedPane.font"),static_call!(laf::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            let ty = l.classes.load(INS)?;
            let theme = l.classes.load(laf::METAL)?;
            c.extend([
                static_call!(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                RefTestNonNull(HeapType::Concrete(theme)),
                LocalSet(2),
            ]);
            for (key, regular, metal) in [
                ("tabInsets", [0, 4, 1, 4], [0, 9, 1, 9]),
                ("tabAreaInsets", [3, 2, 0, 2], [2, 2, 0, 6]),
                ("selectedTabPadInsets", [2, 2, 2, 1], [2, 2, 2, 1]),
                ("contentBorderInsets", [2, 2, 3, 3], [4, 2, 3, 3]),
            ] {
                c.extend([
                    lit!(&format!("TabbedPane.{key}")),
                    static_call!(
                        laf::MANAGER,
                        "getInsets",
                        "(Ljava/lang/Object;)Ljava/awt/Insets;"
                    ),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(ty),
                    LocalTee(1),
                ]);
                for (a, b) in regular.into_iter().zip(metal) {
                    c.extend([I32Const(b), I32Const(a), LocalGet(2), Select]);
                }
                c.extend([ctor!(INS, "(IIII)V"), End]);
                put!(key, spec::INSETS, LocalGet(1));
            }
            for (key, fallback) in [("textIconGap", 4), ("tabRunOverlay", 2)] {
                let integer = l.classes.load("java/lang/Integer")?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    lit!(&format!("TabbedPane.{key}")),
                    static_call!(
                        laf::MANAGER,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(integer)),
                    If(INT),
                    LocalGet(1),
                    call!("java/lang/Integer", "intValue", "()I"),
                    Else,
                    I32Const(fallback),
                    End,
                    set!(key, "I"),
                ]);
            }
        }
        let color = "javax/swing/plaf/ColorUIResource";
        let ty = l.allocate(class, color)?;
        for &(key, suffix, rgb) in if n == BASIC {
            basic.as_slice()
        } else {
            metal.as_slice()
        } {
            c.extend([
                lit!(&format!("TabbedPane.{suffix}")),
                static_call!(
                    laf::MANAGER,
                    "getColor",
                    "(Ljava/lang/Object;)Ljava/awt/Color;"
                ),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(1),
                I32Const(rgb),
                ctor!(color, "(I)V"),
                End,
            ]);
            put!(key, spec::COLOR, LocalGet(1));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
