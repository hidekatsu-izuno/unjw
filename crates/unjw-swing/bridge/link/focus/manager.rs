use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($owner:expr,$k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, $owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$i:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($i),
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! current {
        () => {
            Call(l.call(
                class,
                &method(AWT, "getCurrentKeyboardFocusManager", READ_AWT),
                false,
            )?)
        };
    }
    macro_rules! make{($ty:expr,$i:expr,$sig:expr $(,$v:expr)*)=>{{
        let id=l.allocate(class,$ty)?;
        c.extend([l.new_object(id),LocalTee($i),$($v,)*constructor(l,class,$ty,$sig,true)?]);
    }}}
    match (n, k) {
        (MANAGER, "<init>") => {}
        (MANAGER, "getCurrentManager") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                current!(),
                LocalTee(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MANAGER)?)),
                If(E),
                LocalGet(0),
                Return,
                End,
            ]);
            make!(DELEGATE, 1, SET_AWT, LocalGet(0));
            c.push(LocalGet(1));
        }
        (MANAGER, "setCurrentManager") => {
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(DELEGATE)?)),
                If(E),
                LocalGet(0),
                call!(DELEGATE, "getDelegate", READ_AWT),
                LocalSet(0),
                End,
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(AWT, "setCurrentKeyboardFocusManager", SET_AWT),
                    false,
                )?),
            ]);
        }
        (MANAGER, "disableSwingFocusManager" | "isFocusManagerEnabled") => {
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: "disabled".into(),
                        descriptor: "Z".into(),
                    },
                    true,
                    k == "disableSwingFocusManager",
                )?
                .index;
            c.extend([GlobalGet(idx), I32Eqz]);
            if k == "disableSwingFocusManager" {
                let policy = l.allocate(class, STANDARD)?;
                c.extend([
                    If(E),
                    I32Const(1),
                    GlobalSet(idx),
                    current!(),
                    l.new_object(policy),
                    call!(AWT, "setDefaultFocusTraversalPolicy", SET_POLICY),
                    End,
                ]);
            }
        }
        (DEFAULT_MANAGER, "<init>") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(0), constructor(l, class, MANAGER, "()V", false)?]);
            make!(GLUE, 1, INIT_MANAGER, LocalGet(0));
            put!("gluePolicy", POLICY_TYPE, 1);
            make!(TAB, 1, INIT_MANAGER, LocalGet(0));
            make!(LAYOUT, 2, SET_CMP, LocalGet(1));
            put!("layoutPolicy", POLICY_TYPE, 2);
            make!(COMPARATOR, 1, "()V");
            put!("comparator", CMP_TYPE, 1);
            c.push(LocalGet(0));
            get!(n, "gluePolicy", POLICY_TYPE);
            c.push(call!(AWT, "setDefaultFocusTraversalPolicy", SET_POLICY));
        }
        (DEFAULT_MANAGER, "compareTabOrder") => {
            get!(n, "comparator", CMP_TYPE);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(COMPARATOR, "compare", COMPARE),
                I32Const(0),
                I32LtS,
            ]);
        }
        (DEFAULT_MANAGER, _) => {
            locals.push(PAYLOAD);
            let tmp = if d == STEP { 3 } else { 2 };
            c.extend([
                LocalGet(1),
                call!(CONT, "isFocusCycleRoot", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(COMP, "getFocusCycleRootAncestor", PARENT),
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                End,
                LocalGet(1),
                call!(CONT, "getFocusTraversalPolicy", READ_POLICY),
                LocalTee(tmp),
            ]);
            get!(n, "gluePolicy", POLICY_TYPE);
            c.extend([RefEq, If(E)]);
            get!(n, "comparator", CMP_TYPE);
            c.extend([
                LocalGet(1),
                call!(COMP, "getComponentOrientation", GET_ORIENTATION),
                call!(COMPARATOR, "setComponentOrientation", ORIENT),
            ]);
            get!(n, "layoutPolicy", POLICY_TYPE);
            c.extend([LocalSet(tmp), End, LocalGet(tmp), LocalGet(1)]);
            if d == STEP {
                c.push(LocalGet(2));
            }
            c.push(call!(POLICY, k, d));
        }
        (DELEGATE, "<init>") => {
            c.extend([
                LocalGet(0),
                constructor(l, class, DEFAULT_MANAGER, "()V", false)?,
            ]);
            put!("delegate", AWT_TYPE, 1);
            c.push(LocalGet(0));
            get!(DEFAULT_MANAGER, "gluePolicy", POLICY_TYPE);
            c.push(call!(
                DELEGATE,
                "setDefaultFocusTraversalPolicy",
                SET_POLICY
            ));
        }
        (DELEGATE, "getDelegate") => get!(n, "delegate", AWT_TYPE),
        (DELEGATE, _) => {
            if k == "setDefaultFocusTraversalPolicy" {
                get!(n, "delegate", AWT_TYPE);
                c.extend([RefIsNull, If(E), Return, End]);
            }
            get!(n, "delegate", AWT_TYPE);
            for i in 1..=l.signature(d)?.params.len() {
                c.push(LocalGet(i as u32));
            }
            c.push(call!(AWT, k, d));
        }
        (GLUE | TAB, "<init>") => put!("manager", MANAGER_TYPE, 1),
        (TAB, "compare") => {
            c.extend([
                LocalGet(1),
                LocalGet(2),
                RefEq,
                If(E),
                I32Const(0),
                Return,
                End,
                I32Const(-1),
                I32Const(1),
            ]);
            get!(n, "manager", MANAGER_TYPE);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(DEFAULT_MANAGER, "compareTabOrder", TAB_ORDER),
                Select,
            ]);
        }
        (GLUE, _) => {
            get!(n, "manager", MANAGER_TYPE);
            c.push(LocalGet(1));
            if d == STEP {
                c.push(LocalGet(2));
            }
            c.push(call!(
                DEFAULT_MANAGER,
                if k == "getDefaultComponent" {
                    "getFirstComponent"
                } else {
                    k
                },
                d
            ));
        }
        _ => bail!("unexpected manager {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
