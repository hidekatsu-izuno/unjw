//! Date objects are copied by Calendar.getTime/setTime. Calendar arithmetic
//! and calls to application-defined limits are dispatched by the host.
use super::*;
const CAL: &str = "java/util/Calendar";
const DATE: &str = "java/util/Date";
const GET: &str = "()Ljava/util/Date;";
const SET: &str = "(Ljava/util/Date;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut fields = [0; 4];
    for (i, (name, ty)) in DATE_FIELDS.into_iter().enumerate() {
        fields[i] = slot(l, class, m, SPINNER_DATE, name, ty)?
    }
    let [calendar, start, end, unit] = fields;
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! virtual_id {
        ($owner:expr,$name:expr,$desc:expr) => {
            l.virtual_call(class, &method($owner, $name, $desc), false)?
                .0
        };
    }
    macro_rules! instance {
        () => {
            l.call(
                class,
                &method(CAL, "getInstance", "()Ljava/util/Calendar;"),
                false,
            )?
        };
    }
    macro_rules! check_field {
        ($i:expr) => {{
            c.extend([
                LocalGet($i),
                Call(l.import(Import::SwingSpinnerCalendarField)),
                I32Eqz,
            ]);
            reject(l, "invalid calendarField", &mut c);
        }};
    }
    match key {
        "<init>" if m.descriptor == "()V" => {
            locals.push(PAYLOAD);
            let d = l.allocate(class, DATE)?;
            let init = l
                .construct(class, &method(DATE, key, "()V"), d, d)?
                .context("current date")?;
            let ctor = l
                .construct(class, &method(SPINNER_DATE, key, DATE_INIT), class, class)?
                .context("date spinner")?;
            c.extend([
                l.new_object(d),
                LocalTee(1),
                Call(init),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                I32Const(5),
                Call(ctor),
            ]);
        }
        "<init>" => {
            let base = l.classes.load(ABSTRACT_SPINNER)?;
            let init = l
                .construct(class, &method(ABSTRACT_SPINNER, key, "()V"), base, class)?
                .context("spinner base")?;
            c.extend([LocalGet(0), Call(init), LocalGet(1), RefIsNull]);
            reject(l, "value is null", &mut c);
            check_field!(4);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                comparator(l, class)?,
                Call(l.import(Import::SwingSpinnerBounds)),
                I32Eqz,
            ]);
            reject(l, "(start <= value <= end) is false", &mut c);
            c.extend([
                LocalGet(0),
                cast(class),
                Call(instance!()),
                store(class, calendar),
            ]);
            for (i, index) in [(2, start), (3, end), (4, unit)] {
                c.extend([LocalGet(0), cast(class), LocalGet(i), store(class, index)]);
            }
            field(class, calendar, 0, &mut c);
            c.extend([LocalGet(1), Call(virtual_id!(CAL, "setTime", SET))]);
        }
        "getNextValue" | "getPreviousValue" => {
            for index in fields {
                field(class, index, 0, &mut c)
            }
            c.extend([
                I32Const(if key == "getNextValue" { 1 } else { -1 }),
                RefFunc(instance!()),
                RefFunc(virtual_id!(CAL, "getTime", GET)),
                RefFunc(virtual_id!(CAL, "setTime", SET)),
                RefFunc(virtual_id!(CAL, "add", "(II)V")),
                comparator(l, class)?,
                Call(l.import(Import::SwingSpinnerDate)),
            ]);
        }
        "getDate" | "getValue" => {
            field(class, calendar, 0, &mut c);
            c.push(Call(virtual_id!(CAL, "getTime", GET)));
        }
        "getStart" => field(class, start, 0, &mut c),
        "getEnd" => field(class, end, 0, &mut c),
        "getCalendarField" => field(class, unit, 0, &mut c),
        "setStart" | "setEnd" | "setValue" | "setCalendarField" => {
            let index = match key {
                "setStart" => start,
                "setEnd" => end,
                "setCalendarField" => unit,
                _ => calendar,
            };
            if index == unit {
                check_field!(1)
            }
            if index == calendar {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(DATE)?)),
                    I32Eqz,
                ]);
                reject(l, "illegal value", &mut c);
            }
            c.push(LocalGet(1));
            field(class, index, 0, &mut c);
            if index == calendar {
                c.push(Call(virtual_id!(CAL, "getTime", GET)))
            }
            if index == unit {
                c.push(I32Eq)
            } else {
                c.push(Call(l.call(
                    class,
                    &method(
                        "java/util/Objects",
                        "equals",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                    ),
                    false,
                )?));
            }
            c.extend([I32Eqz, If(EMPTY)]);
            if index == calendar {
                field(class, calendar, 0, &mut c);
                c.extend([LocalGet(1), Call(virtual_id!(CAL, "setTime", SET))]);
            } else {
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
            }
            c.extend([
                LocalGet(0),
                Call(virtual_id!(ABSTRACT_SPINNER, "fireStateChanged", "()V")),
                End,
            ]);
        }
        _ => bail!("unknown date spinner method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
