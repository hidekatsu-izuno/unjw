//! WasmGC adapter for the Rust JRMP endpoint. Java sockets, object streams,
//! JSSE and user callbacks live in the guest. Only bounded byte records and
//! scalar handles cross the import boundary.
use super::super::documents::{cast, field, nonnull};
use super::*;
use crate::java::classfile::remote_rmi::*;
use W::*;
use unjw_remote_rmi::{Action, binding, event};
mod calls;
mod listener;
mod streams;

const EMPTY: BlockType = BlockType::Empty;
const SOCKET: &str = "java/net/Socket";
const LISTENER: &str = "java/net/ServerSocket";
const DATA_IN: &str = "java/io/DataInputStream";
const DATA_OUT: &str = "java/io/DataOutputStream";
const OBJECT_IN: &str = "java/io/ObjectInputStream";
const OBJECT_OUT: &str = "java/io/ObjectOutputStream";
const BYTES: &str = "java/io/ByteArrayOutputStream";
const OBJ_ID: &str = "java/rmi/server/ObjID";
const IO: &str = "java/io/IOException";
const ADDRESS: &str = "java/net/InetAddress";
const IN_CTOR: &str = "(Ljava/io/InputStream;)V";
const OUT_CTOR: &str = "(Ljava/io/OutputStream;)V";
const OBJECTS: &str = "[Ljava/lang/Object;";

type Op = W<'static>;
fn method(owner: &str, name: &str, desc: &str) -> MethodRef {
    MethodRef {
        class: owner.into(),
        name: name.into(),
        descriptor: desc.into(),
    }
}
fn get(i: u32) -> Op {
    LocalGet(i)
}
fn null() -> Op {
    RefNull(NULL_REF)
}

struct Guest<'a, R: Read + Seek> {
    l: &'a mut Linker<R>,
    class: u32,
    m: &'a MethodRef,
    c: Vec<Op>,
    params: u32,
    locals: Vec<ValType>,
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let params = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut g = Guest {
        l,
        class,
        m,
        c: vec![],
        locals: vec![],
        params,
    };
    nonnull(0, g.l, &mut g.c);
    if m.class == SERVER {
        g.listener()?;
    } else {
        g.stream_hook()?;
    }
    g.c.push(End);
    Ok(Body::new(g.locals, g.c))
}

impl<R: Read + Seek> Guest<'_, R> {
    fn local(&mut self, ty: ValType) -> u32 {
        let i = self.params + self.locals.len() as u32;
        self.locals.push(ty);
        i
    }
    fn object(&mut self) -> u32 {
        self.local(PAYLOAD)
    }
    fn int(&mut self) -> u32 {
        self.local(ValType::I32)
    }
    fn literal(&mut self, s: &str) -> Op {
        Call(
            self.l
                .string_literal(&s.encode_utf16().collect::<Vec<_>>())
                .1,
        )
    }
    fn invoke(&mut self, owner: &str, name: &str, desc: &str) -> Result<()> {
        let class = self.l.classes.load(owner)?;
        let interface = self.l.classes.is_interface(class);
        let id = self
            .l
            .virtual_call(self.class, &method(owner, name, desc), interface)
            .with_context(|| format!("remote-rmi binding {owner}.{name}{desc}"))?
            .0;
        self.c.push(Call(id));
        Ok(())
    }
    fn call(
        &mut self,
        owner: &str,
        name: &str,
        desc: &str,
        args: impl IntoIterator<Item = Op>,
    ) -> Result<()> {
        self.c.extend(args);
        self.invoke(owner, name, desc)
    }
    fn static_call(&mut self, owner: &str, name: &str, desc: &str) -> Result<()> {
        self.c.push(Call(self.l.call(
            self.class,
            &method(owner, name, desc),
            false,
        )?));
        Ok(())
    }
    fn new(&mut self, owner: &str, desc: &str, args: impl IntoIterator<Item = Op>) -> Result<u32> {
        let id = self.l.allocate(self.class, owner)?;
        let init = self
            .l
            .construct(self.class, &method(owner, "<init>", desc), id, id)?
            .with_context(|| format!("missing constructor {owner}{desc}"))?;
        let obj = self.object();
        self.c.extend([self.l.new_object(id), LocalTee(obj)]);
        self.c.extend(args);
        self.c.push(Call(init));
        Ok(obj)
    }
    fn fail(&mut self, owner: &str, message: &str) -> Result<()> {
        let error = if message.is_empty() {
            self.new(owner, "()V", [])?
        } else {
            let text = self.literal(message);
            self.new(owner, "(Ljava/lang/String;)V", [text])?
        };
        self.c.extend([get(error), Throw(TAG)]);
        Ok(())
    }
    fn check(&mut self, owner: &str) -> Result<()> {
        let id = self.l.classes.load(owner)?;
        let tmp = self.object();
        self.l.bytecode_cast(id, tmp, &mut self.c);
        Ok(())
    }
    fn is(&mut self, owner: &str) -> Result<()> {
        let id = self.l.classes.load(owner)?;
        self.l.type_test(id, &mut self.c);
        Ok(())
    }
    fn slot(&mut self, owner: &str, key: &str) -> Result<u32> {
        let ty = match key {
            "closed" => "Z",
            "handle" => "J",
            _ => "Ljava/lang/Object;",
        };
        Ok(self
            .l
            .field(
                self.class,
                self.m,
                &FieldRef {
                    class: owner.into(),
                    name: key.into(),
                    descriptor: ty.into(),
                },
                false,
                true,
            )?
            .index)
    }
    fn read(&mut self, key: &str) -> Result<()> {
        let i = self.slot(&self.m.class, key)?;
        field(self.class, i, 0, &mut self.c);
        Ok(())
    }
    fn save(&mut self, key: &str, value: Op) -> Result<()> {
        let field_index = self.slot(&self.m.class, key)?;
        self.c.extend([
            get(0),
            cast(self.class),
            value,
            StructSet {
                struct_type_index: self.class,
                field_index,
            },
        ]);
        Ok(())
    }
    fn array(&mut self, ty: &str, n: i32) -> Result<u32> {
        let id = self.l.classes.load(ty)?;
        let a = self.object();
        self.c
            .extend([I32Const(n), self.l.new_array(id), LocalSet(a)]);
        Ok(a)
    }
    fn single_byte(&mut self, v: Op) -> Result<u32> {
        let a = self.array("[B", 1)?;
        let ty = self.l.classes.load("[B")?;
        self.c
            .extend([get(a), cast(ty), I32Const(0), v, ArraySet(ty)]);
        Ok(a)
    }
    fn request(&mut self, event: i32, data: Option<u32>) -> Result<()> {
        let bytes = self.l.classes.load("[B")?;
        if event == event::OPEN {
            self.c.push(I64Const(0));
        } else {
            self.read("handle")?;
        }
        self.c.push(I32Const(event));
        if let Some(data) = data {
            self.c.push(get(data));
        } else {
            self.read("empty")?;
        }
        self.c.push(cast(bytes));
        self.read("reply")?;
        self.c
            .extend([cast(bytes), Call(self.l.import(Import::RemoteRmi))]);
        if event != event::OPEN {
            self.c.push(I32WrapI64);
        }
        Ok(())
    }
    fn step(&mut self, event: i32, data: Option<u32>) -> Result<u32> {
        let result = self.int();
        self.request(event, data)?;
        self.c.extend([LocalTee(result), I32Eqz, If(EMPTY)]);
        self.fail(IO, "Invalid request or closed server")?;
        self.c.push(End);
        Ok(result)
    }
    fn record(&mut self) -> Result<(u32, u32)> {
        let bytes = self.new(BYTES, "()V", [])?;
        let record = self.new(RECORD, OUT_CTOR, [get(bytes)])?;
        Ok((bytes, record))
    }
    fn bytes(&mut self, sink: u32) -> Result<u32> {
        let data = self.object();
        self.call(BYTES, "toByteArray", "()[B", [get(sink)])?;
        self.c.push(LocalSet(data));
        Ok(data)
    }
    fn write_id(&mut self, out: u32) -> Result<()> {
        let id = self.new(OBJ_ID, "()V", [])?;
        self.call(
            OBJ_ID,
            "write",
            "(Ljava/io/ObjectOutput;)V",
            [get(id), get(out)],
        )
    }
    fn endpoint(&mut self, out: u32, owner: &str, socket: u32, port: &str) -> Result<()> {
        self.call(
            ADDRESS,
            "getHostAddress",
            "()Ljava/lang/String;",
            [get(out), get(1)],
        )?;
        self.invoke(DATA_OUT, "writeUTF", "(Ljava/lang/String;)V")?;
        self.call(owner, port, "()I", [get(out), get(socket)])?;
        self.invoke(DATA_OUT, "writeInt", "(I)V")
    }
    fn begin_try(&mut self) {
        self.c.push(Block(EMPTY));
        exceptions::open_catch(&mut self.c);
    }
    fn catch(&mut self, exception: &str) -> Result<u32> {
        self.c.push(Br(2));
        exceptions::close_catch(&mut self.c);
        let ex = self.object();
        self.c.push(LocalTee(ex));
        self.is(exception)?;
        self.c.extend([I32Eqz, If(EMPTY), get(ex), Throw(TAG), End]);
        Ok(ex)
    }
}
