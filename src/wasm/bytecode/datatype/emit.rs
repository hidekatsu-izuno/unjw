mod bridge;
use super::super::{crypto, documents, standard};
use super::*;

enum Arg {
    Zero,
    Int(u32),
    Long(u32),
    Id,
    Other(Class),
    Big(u32),
    Undefined,
}
fn literal<R: Read + Seek>(s: &str, l: &mut Linker<R>) -> W<'static> {
    W::Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}

struct State {
    data: u32,
    number: u32,
    chars: u32,
}
impl State {
    fn empty(&self, c: &mut Vec<W<'static>>) {
        c.extend([W::I32Const(0), W::ArrayNewDefault(self.chars)])
    }
    fn read(&self, class: u32, c: &mut Vec<W<'static>>) {
        field(class, 0, 0, c);
        c.push(W::LocalSet(self.data))
    }
    fn write(&self, class: u32, c: &mut Vec<W<'static>>) {
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::LocalGet(self.data),
            W::StructSet {
                struct_type_index: class,
                field_index: 0,
            },
        ])
    }
    // A provider-defined Duration exposes fields through getField and
    // getSign. Snapshot those values without modifying the provider object.
    fn duration<R: Read + Seek>(
        &self,
        local: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let duration = Builtin::Datatype(Duration);
        field(l.classes.load_builtin(duration), 0, local, c);
        c.extend([W::LocalTee(self.data), W::RefIsNull, W::If(BlockType::Empty)]);
        self.empty(c);
        c.push(W::LocalSet(self.data));
        let constants = Builtin::Datatype(Constants);
        let ty = l.classes.load_builtin(constants);
        let get = virtual_call(duration, "getField",
            "(Ljavax/xml/datatype/DatatypeConstants$Field;)Ljava/lang/Number;", l)?;
        c.push(W::Call(l.initialize(ty)));
        let value = self.data + 3;
        for (i, name) in super::super::xml_constants::DATATYPES[..6].iter().enumerate() {
            c.extend([
                W::LocalGet(local),
                W::GlobalGet(l.object_constant(constants, name).index),
                W::Call(get),
                W::LocalSet(value),
            ]);
            self.invoke(DUR_BIG + i as i32, Arg::Big(value), l, c)?;
        }
        c.extend([
            W::LocalGet(local),
            W::Call(virtual_call(duration, "getSign", "()I", l)?),
            W::I32Const(0),
            W::I32GeS,
            W::LocalSet(self.number),
        ]);
        self.invoke(DUR_SET + 6, Arg::Int(self.number), l, c)?;
        c.push(W::End);
        Ok(())
    }
    fn create<R: Read + Seek>(&self, kind: Class, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
        c.push(W::LocalGet(self.data));
        if kind == CalendarImpl {
            c.push(W::LocalGet(self.data))
        }
        c.push(W::StructNew(l.builtin_instance(Builtin::Datatype(kind))))
    }
    fn invoke<R: Read + Seek>(
        &self,
        op: i32,
        arg: Arg,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        self.empty(c);
        c.extend([W::I32Const(op), W::LocalGet(self.data), cast(self.chars)]);
        match arg {
            Arg::Other(owner) => {
                nonnull(1, l, c);
                if owner == Duration {
                    // The first operand is already on the Wasm stack.
                    self.duration(1, l, c)?;
                    c.push(W::LocalGet(self.data));
                } else {
                    field(l.builtin_instance(Builtin::Datatype(owner)), 0, 1, c);
                }
                c.push(cast(self.chars));
            }
            Arg::Big(i) => {
                c.extend([
                    W::LocalGet(i),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                self.empty(c);
                let convert = if op == CAL_BIG + 6 || op == DUR_MUL {
                    virtual_call(
                        Builtin::Crypto(crypto::Class::BigDecimal),
                        "toPlainString",
                        "()Ljava/lang/String;",
                        l,
                    )?
                } else {
                    l.object_to_string()?
                };
                c.extend([W::Else, W::LocalGet(i), W::Call(convert)]);
                c.extend(standard::backing(l.runtime_string(), self.chars));
                c.extend([W::End, cast(self.chars)]);
            }
            _ => self.empty(c),
        }
        match arg {
            Arg::Int(i) => c.extend([W::LocalGet(i), W::I64ExtendI32S]),
            Arg::Long(i) => c.push(W::LocalGet(i)),
            Arg::Id => {
                nonnull(1, l, c);
                field(l.builtin_instance(Builtin::Datatype(Field)), 0, 1, c);
                c.push(W::I64ExtendI32S)
            }
            Arg::Undefined => c.push(W::I64Const(UNDEF as i64)),
            _ => c.push(W::I64Const(0)),
        }
        c.extend([
            W::Call(l.import(Import::XmlDatatype)),
            W::LocalSet(self.number),
            W::LocalTee(self.data),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        if op == DUR_FIELD || (40..=46).contains(&op) {
            c.extend([
                W::LocalGet(self.number),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::RefNull(RefType::EQREF.heap_type),
                W::Return,
                W::End,
            ]);
        }
        for (n, e) in [
            (STATE, Builtin::IllegalStateException),
            (UNSUPPORTED, Builtin::UnsupportedOperationException),
        ] {
            c.extend([
                W::LocalGet(self.number),
                W::I32Const(n),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            throw(e, l, c);
            c.push(W::End);
        }
        throw(Builtin::IllegalArgumentException, l, c);
        c.push(W::End);
        Ok(())
    }
    fn configure<R: Read + Seek>(
        &self,
        kind: Option<i32>,
        args: &str,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        for (idx, ch) in args.bytes().enumerate() {
            let i = idx as u32 + 1;
            let (op, arg) = if ch.is_ascii_digit() {
                (if kind.is_some() { DUR_SET } else { CAL_SET }, Arg::Int(i))
            } else {
                (if kind.is_some() { DUR_BIG } else { CAL_BIG }, Arg::Big(i))
            };
            let field = if ch.is_ascii_digit() {
                ch - b'0'
            } else {
                ch - b'a'
            };
            self.invoke(op + field as i32, arg, l, c)?;
        }
        Ok(())
    }
    fn number_object<R: Read + Seek>(
        &self,
        decimal: bool,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let target = Builtin::Crypto(if decimal {
            crypto::Class::BigDecimal
        } else {
            crypto::Class::BigInteger
        });
        let class = l.builtin_instance(target);
        let method = MethodRef {
            class: target.name().into(),
            name: "<init>".into(),
            descriptor: "(Ljava/lang/String;)V".into(),
        };
        c.extend([
            W::LocalGet(self.data),
            cast(self.chars),
            W::StructNew(l.runtime_string()),
            W::LocalSet(self.data + 2),
            W::StructNewDefault(class),
            W::LocalTee(self.data),
            W::LocalGet(self.data + 2),
            W::Call(
                l.construct(class, &method, class, class)?
                    .expect("numeric constructor"),
            ),
            W::LocalGet(self.data),
        ]);
        Ok(())
    }
}

impl Method {
    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<super::super::Body> {
        let c = &mut code;
        let first = match self {
            Self::NewCalendar(args) | Self::NewDuration(_, args) | Self::SetTime(args) => {
                args.len() as u32 + 1
            }
            Self::Compare(..) | Self::Set(..) | Self::FieldValue(_) | Self::Update(CAL_ADD) => 2,
            Self::DurationOp(op, _) if op != DUR_NEG => 2,
            Self::Provider(2) | Self::FromGregorian | Self::TimeZone | Self::Elapsed(..) => 2,
            Self::ToGregorian(true) => 4,
            Self::Provider(_) => 0,
            _ => 1,
        };
        let st = State {
            data: first,
            number: first + 1,
            chars: l.classes.load("[C")?,
        };
        match self {
            Self::Init | Self::FactoryInit => {}
            Self::FromGregorian => bridge::from(&st, l, c)?,
            Self::ToGregorian(defaults) => bridge::to(defaults, &st, l, c)?,
            Self::TimeZone => bridge::zone(class, &st, l, c)?,
            Self::Elapsed(date, mode) => bridge::elapsed(class, date, mode, &st, l, c)?,
            Self::Provider(k) => {
                if k == 2 {
                    c.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
                    throw(Builtin::Datatype(ConfigException), l, c);
                    c.extend([
                        W::End,
                        W::LocalGet(0),
                        literal(&FactoryImpl.name().replace('/', "."), l),
                        W::Call(virtual_call(
                            Builtin::String,
                            "equals",
                            "(Ljava/lang/Object;)Z",
                            l,
                        )?),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    throw(Builtin::Datatype(ConfigException), l, c);
                    c.push(W::End)
                }
                c.push(W::StructNewDefault(
                    l.builtin_instance(Builtin::Datatype(FactoryImpl)),
                ));
            }
            Self::Get(i) => field(class, i, 0, c),
            Self::NewCalendar(args) | Self::NewDuration(_, args) => {
                let kind = if let Self::NewDuration(k, _) = self {
                    Some(k)
                } else {
                    None
                };
                if args == "S" {
                    nonnull(1, l, c);
                    c.extend(standard::text(1, l.runtime_string(), st.chars))
                } else {
                    st.empty(c)
                }
                c.push(W::LocalSet(first));
                match args {
                    "S" => st.invoke(kind.map_or(CAL_PARSE, |k| DUR_PARSE + k), Arg::Zero, l, c)?,
                    "J" => st.invoke(DUR_MILLIS + kind.unwrap(), Arg::Long(1), l, c)?,
                    _ => {
                        st.configure(kind, args, l, c)?;
                        st.invoke(kind.map_or(CAL_CHECK, |k| DUR_CHECK + k), Arg::Zero, l, c)?
                    }
                }
                st.create(
                    if kind.is_some() {
                        DurationImpl
                    } else {
                        CalendarImpl
                    },
                    l,
                    c,
                );
            }
            Self::Clear | Self::Reset => {
                if matches!(self, Self::Clear) {
                    st.empty(c)
                } else {
                    field(class, 1, 0, c)
                }
                c.push(W::LocalSet(first));
                st.write(class, c);
            }
            Self::Clone => {
                st.read(class, c);
                st.create(CalendarImpl, l, c)
            }
            Self::Set(i, big) => {
                st.read(class, c);
                let (op, arg) = if big {
                    (CAL_BIG, Arg::Big(1))
                } else {
                    (CAL_SET, Arg::Int(1))
                };
                st.invoke(op + i, arg, l, c)?;
                st.write(class, c)
            }
            Self::CalendarText => {
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Datatype(Calendar), "toXMLFormat", "()Ljava/lang/String;", l)?),
                ]);
            }
            Self::SetTime(args) => {
                // Preserve atomic validation of the built-in representation.
                st.read(class, c);
                c.extend([W::LocalGet(first), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                st.configure(None, args, l, c)?;
                if args.len() == 3 {
                    st.invoke(CAL_SET + 6, Arg::Undefined, l, c)?;
                }
                st.invoke(CAL_CHECK, Arg::Zero, l, c)?;
                st.write(class, c);
                c.extend([W::Return, W::End]);
                let calendar = Builtin::Datatype(Calendar);
                for (i, setter) in ["setHour", "setMinute", "setSecond"].iter().enumerate() {
                    c.extend([W::LocalGet(0), W::LocalGet(i as u32 + 1),
                        W::Call(virtual_call(calendar, setter, "(I)V", l)?)]);
                }
                c.push(W::LocalGet(0));
                if args.ends_with('6') {
                    c.extend([W::LocalGet(4), W::Call(virtual_call(calendar, "setMillisecond", "(I)V", l)?)]);
                } else {
                    c.push(if args.len() == 3 { W::RefNull(RefType::EQREF.heap_type) } else { W::LocalGet(4) });
                    c.push(W::Call(virtual_call(calendar, "setFractionalSecond", "(Ljava/math/BigDecimal;)V", l)?));
                }
            }
            Self::Int(op) if op == CAL_GET + 6 => {
                st.read(class, c);
                c.extend([W::LocalGet(first), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                st.invoke(op, Arg::Zero, l, c)?;
                c.extend([W::LocalGet(st.number), W::Return, W::End]);
                let decimal = Builtin::Crypto(crypto::Class::BigDecimal);
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(Builtin::Datatype(Calendar), "getFractionalSecond", "()Ljava/math/BigDecimal;", l)?),
                    W::LocalTee(first),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(UNDEF),
                    W::Else,
                    W::LocalGet(first),
                    W::I32Const(3),
                    W::Call(virtual_call(decimal, "movePointRight", "(I)Ljava/math/BigDecimal;", l)?),
                    W::Call(virtual_call(decimal, "intValue", "()I", l)?),
                    W::End,
                ]);
            }
            Self::Int(op) | Self::Display(op) | Self::Big(op) | Self::Schema(op) => {
                if op >= DUR_PARSE {
                    st.duration(0, l, c)?;
                } else {
                    st.read(class, c);
                }
                st.invoke(op, Arg::Zero, l, c)?;
                match self {
                    Self::Int(_) => c.push(W::LocalGet(st.number)),
                    Self::Big(_) => st.number_object(op == CAL_GET_BIG + 6, l, c)?,
                    Self::Display(_) => c.extend([
                        W::LocalGet(first),
                        cast(st.chars),
                        W::StructNew(l.runtime_string()),
                    ]),
                    _ => {
                        c.extend([
                            W::LocalGet(first),
                            cast(st.chars),
                            W::StructNew(l.runtime_string()),
                            W::LocalSet(first),
                        ]);
                        if op == DUR_TYPE {
                            c.extend([
                                W::LocalGet(first),
                                literal("duration", l),
                                W::Call(virtual_call(
                                    Builtin::String,
                                    "equals",
                                    "(Ljava/lang/Object;)Z",
                                    l,
                                )?),
                                W::If(BlockType::Result(PAYLOAD)),
                                literal("http://www.w3.org/2001/XMLSchema", l),
                                W::Else,
                                literal("http://www.w3.org/2003/11/xpath-datatypes", l),
                                W::End,
                            ]);
                        } else {
                            c.push(literal("http://www.w3.org/2001/XMLSchema", l))
                        }
                        c.extend([
                            W::LocalGet(first),
                            literal("", l),
                            W::StructNew(l.builtin_instance(Builtin::Document(
                                documents::Class::XmlQualifiedName,
                            ))),
                        ])
                    }
                }
            }
            Self::FieldValue(isset) => {
                st.read(class, c);
                st.invoke(if isset { DUR_ISSET } else { DUR_FIELD }, Arg::Id, l, c)?;
                c.push(W::LocalGet(st.number));
                if !isset {
                    c.push(W::If(BlockType::Result(PAYLOAD)));
                    st.number_object(true, l, c)?;
                    c.push(W::Else);
                    st.number_object(false, l, c)?;
                    c.push(W::End)
                }
            }
            Self::Compare(kind, mode) => {
                if mode == 1 {
                    c.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(HeapType::Concrete(class)),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                        W::Return,
                        W::End,
                    ])
                }
                st.read(class, c);
                st.invoke(
                    if kind == Calendar {
                        CAL_COMPARE
                    } else {
                        DUR_COMPARE
                    },
                    Arg::Other(kind),
                    l,
                    c,
                )?;
                c.push(W::LocalGet(st.number));
                if mode != 0 {
                    c.extend([
                        W::I32Const(match mode {
                            1 => 0,
                            2 => -1,
                            _ => 1,
                        }),
                        W::I32Eq,
                    ])
                }
            }
            Self::Update(op) => {
                st.read(class, c);
                st.invoke(
                    op,
                    if op == CAL_ADD {
                        Arg::Other(Duration)
                    } else {
                        Arg::Zero
                    },
                    l,
                    c,
                )?;
                if op == CAL_ADD {
                    st.write(class, c)
                } else {
                    st.create(CalendarImpl, l, c)
                }
            }
            Self::DurationOp(op, int) => {
                st.duration(0, l, c)?;
                let arg = match op {
                    DUR_NEG => Arg::Zero,
                    DUR_MUL if int => Arg::Int(1),
                    DUR_MUL => {
                        nonnull(1, l, c);
                        Arg::Big(1)
                    }
                    _ => Arg::Other(Duration),
                };
                st.invoke(op, arg, l, c)?;
                st.create(DurationImpl, l, c)
            }
        }
        c.push(W::End);
        Ok(super::super::Body::new(
            vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD],
            code,
        ))
    }
}
