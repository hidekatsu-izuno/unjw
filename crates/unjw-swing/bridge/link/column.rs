//! TableColumn couples the two width properties to a shared pair of limits.
//! Commit the new values before notifying guest property listeners.
use super::*;
use unjw_swing::api::column::*;
mod model;
type Op = W<'static>;
const EMPTY: BlockType = BlockType::Empty;
fn literal<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> Op {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if unjw_swing::api::views::renderer::handles(&m.class, &m.name) {
        return super::views::renderer::bind(l, class, m);
    }
    if m.class == COLUMNS {
        return model::bind(l, class, m, c);
    }
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    let support = slot(l, class, m, COLUMN, "changeSupport", PROPS_TY)?;
    macro_rules! prop {
        ($name:expr,$ty:expr) => {
            slot(l, class, m, COLUMN, $name, $ty)?
        };
    }
    macro_rules! set {
        ($name:expr,$ty:expr,$val:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $val,
                store(class, prop!($name, $ty)),
            ])
        };
    }
    macro_rules! call {
        ($name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method(PROPS, $name, $desc), false)?
                    .0,
            )
        };
    }
    if key == "<init>" {
        let id = l.allocate(class, PROPS)?;
        let init = l
            .construct(class, &method(PROPS, key, "(Ljava/lang/Object;)V"), id, id)?
            .context("column property changes")?;
        locals.push(PAYLOAD);
        c.extend([l.new_object(id), LocalTee(next), LocalGet(0), Call(init)]);
        set!("changeSupport", PROPS_TY, LocalGet(next));
        set!("isResizable", "Z", I32Const(1));
        if next > 1 {
            set!("modelIndex", "I", LocalGet(1));
        }
        if next > 3 {
            set!(
                "cellRenderer",
                "Ljavax/swing/table/TableCellRenderer;",
                LocalGet(3)
            );
            set!(
                "cellEditor",
                "Ljavax/swing/table/TableCellEditor;",
                LocalGet(4)
            );
        }
    }
    if key == "<init>" || key.starts_with("set") && key.ends_with("Width") {
        let init = key == "<init>";
        let op = match key {
            "setWidth" => 1,
            "setPreferredWidth" => 2,
            "setMinWidth" => 3,
            "setMaxWidth" => 4,
            _ => 0,
        };
        let base = next + locals.len() as u32;
        locals.extend([ValType::I32; 8]);
        c.extend([
            I32Const(op),
            if init {
                if next >= 3 { LocalGet(2) } else { I32Const(75) }
            } else {
                LocalGet(1)
            },
        ]);
        for (i, prop) in WIDTHS.iter().enumerate() {
            field(class, prop!(prop, "I"), 0, &mut c);
            c.push(LocalTee(base + i as u32));
        }
        c.extend([
            Call(l.import(Import::SwingColumn)),
            LocalSet(base + 7),
            LocalSet(base + 6),
            LocalSet(base + 5),
            LocalSet(base + 4),
        ]);
        for (i, prop) in WIDTHS.iter().enumerate() {
            set!(prop, "I", LocalGet(base + 4 + i as u32));
        }
        if !init {
            for (i, prop) in WIDTHS.iter().enumerate() {
                let old = base + i as u32;
                c.extend([LocalGet(old), LocalGet(old + 4), I32Ne, If(EMPTY)]);
                field(class, support, 0, &mut c);
                c.extend([
                    literal(l, prop),
                    LocalGet(old),
                    LocalGet(old + 4),
                    call!("firePropertyChange", "(Ljava/lang/String;II)V"),
                    End,
                ]);
            }
        }
    } else if key.ends_with("Posting") {
        let idx = prop!("resizedPostingDisableCount", "I");
        c.extend([LocalGet(0), cast(class)]);
        field(class, idx, 0, &mut c);
        c.extend([
            I32Const(if key.starts_with("disable") { 1 } else { -1 }),
            I32Add,
            store(class, idx),
        ]);
    } else if key.contains("PropertyChangeListener") {
        field(class, support, 0, &mut c);
        if next == 2 {
            c.push(LocalGet(1));
        }
        c.push(call!(key, &m.descriptor));
    } else {
        let (_, prop, ty) = COLUMN_PROPERTIES
            .iter()
            .copied()
            .find(|(s, _, _)| key.get(3..) == Some(*s))
            .context("column property")?;
        let idx = prop!(prop, ty);
        if next == 1 {
            field(class, idx, 0, &mut c);
            if prop == "identifier" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    Call(
                        l.virtual_call(
                            class,
                            &method(COLUMN, "getHeaderValue", "()Ljava/lang/Object;"),
                            false,
                        )?
                        .0,
                    ),
                    Return,
                    End,
                    LocalGet(1),
                ]);
            }
        } else {
            let (value_type, desc) = match ty {
                "I" => (ValType::I32, "(Ljava/lang/String;II)V"),
                "Z" => (ValType::I32, "(Ljava/lang/String;ZZ)V"),
                _ => (
                    PAYLOAD,
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
                ),
            };
            locals.push(value_type);
            field(class, idx, 0, &mut c);
            c.push(LocalSet(2));
            set!(prop, ty, LocalGet(1));
            field(class, support, 0, &mut c);
            c.extend([
                literal(l, prop),
                LocalGet(2),
                LocalGet(1),
                call!("firePropertyChange", desc),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
