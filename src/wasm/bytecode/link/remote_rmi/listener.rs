//! Socket handles stay in the application, including accepted TLS sockets.
//! The host owns peer admission, round order, timeouts and connection leases.
use super::*;
const TLS: &str = "javax/net/ssl/SSLServerSocket";
const FACTORY: &str = "javax/net/ssl/SSLServerSocketFactory";

impl<R: Read + Seek> Guest<'_, R> {
    pub(super) fn listener(&mut self) -> Result<()> {
        match self.m.name.as_str() {
            "<init>" => self.open()?,
            "getPort" => {
                self.read("listener")?;
                self.invoke(LISTENER, "getLocalPort", "()I")?;
            }
            "serve" => {
                self.c.push(Loop(EMPTY));
                self.read("closed")?;
                self.c.extend([I32Eqz, If(EMPTY)]);
                self.call(SERVER, "serveOnce", "()V", [get(0)])?;
                self.c.extend([Br(1), End, End]);
            }
            "serveOnce" => self.round()?,
            "close" => self.close()?,
            _ => bail!("unknown RMI listener method"),
        }
        Ok(())
    }
    fn open(&mut self) -> Result<()> {
        for i in [1, 3, 4] {
            nonnull(i, self.l, &mut self.c);
        }
        self.call(ADDRESS, "isAnyLocalAddress", "()Z", [get(1)])?;
        self.c.push(If(EMPTY));
        self.fail(
            "java/lang/IllegalArgumentException",
            "Specify a concrete address",
        )?;
        self.c.push(End);
        self.save("beans", get(3))?;
        self.save("authenticator", get(4))?;
        for (key, ty, len) in [
            ("peers", OBJECTS, 33),
            ("empty", "[B", 0),
            ("reply", "[B", 1024),
        ] {
            let arr = self.array(ty, len)?;
            self.save(key, get(arr))?;
        }
        let tls = self.int();
        if self.m.descriptor == TLS_INIT {
            self.c.extend([get(5), RefIsNull, I32Eqz, LocalSet(tls)]);
        }
        let socket = self.object();
        if self.m.descriptor == TLS_INIT {
            self.c.extend([get(tls), If(EMPTY)]);
            self.call(
                "javax/net/ssl/SSLContext",
                "getServerSocketFactory",
                "()Ljavax/net/ssl/SSLServerSocketFactory;",
                [get(5)],
            )?;
            self.call(
                FACTORY,
                "createServerSocket",
                "(IILjava/net/InetAddress;)Ljava/net/ServerSocket;",
                [get(2), I32Const(32), get(1)],
            )?;
            self.c.extend([LocalSet(socket), Else]);
        }
        let plain = self.new(
            LISTENER,
            "(IILjava/net/InetAddress;)V",
            [get(2), I32Const(32), get(1)],
        )?;
        self.c.extend([get(plain), LocalSet(socket)]);
        if self.m.descriptor == TLS_INIT {
            self.c.push(End);
        }
        self.save("listener", get(socket))?;
        self.begin_try();
        if self.m.descriptor == TLS_INIT {
            self.c.extend([get(tls), If(EMPTY), get(socket)]);
            self.check(TLS)?;
            self.call(TLS, "setNeedClientAuth", "(Z)V", [I32Const(1)])?;
            self.c.push(End);
        }
        let (sink, record) = self.record()?;
        self.write_id(record)?;
        self.call(DATA_OUT, "writeBoolean", "(Z)V", [get(record), get(tls)])?;
        self.endpoint(record, LISTENER, socket, "getLocalPort")?;
        let data = self.bytes(sink)?;
        let handle = self.local(ValType::I64);
        self.request(event::OPEN, Some(data))?;
        self.c.extend([LocalTee(handle), I64Eqz, If(EMPTY)]);
        self.fail(IO, "Cannot initialize remote-rmi")?;
        self.c.push(End);
        self.save("handle", get(handle))?;
        let error = self.catch("java/lang/Throwable")?;
        self.call(LISTENER, "close", "()V", [get(socket)])?;
        self.c.extend([get(error), Throw(TAG), End]);
        Ok(())
    }
    fn peer(&mut self, slot: u32, value: Option<Op>) -> Result<()> {
        let ty = self.l.classes.load(OBJECTS)?;
        self.read("peers")?;
        self.c.extend([cast(ty), get(slot)]);
        if let Some(value) = value {
            self.c.extend([value, ArraySet(ty)]);
        } else {
            self.c.push(ArrayGet(ty));
        }
        Ok(())
    }
    fn round(&mut self) -> Result<()> {
        let accepted = self.object();
        let peer = self.object();
        let slot = self.int();
        let fresh = self.int();
        self.read("closed")?;
        self.c.extend([If(EMPTY), Return, End]);
        self.begin_try();
        self.read("listener")?;
        self.request(event::BEGIN_ROUND, None)?;
        self.invoke(LISTENER, "setSoTimeout", "(I)V")?;
        self.read("listener")?;
        self.invoke(LISTENER, "accept", "()Ljava/net/Socket;")?;
        self.c.push(LocalSet(accepted));
        let error = self.catch(IO)?;
        self.read("closed")?;
        self.c.extend([If(EMPTY), Return, End, get(error)]);
        self.is("java/net/SocketTimeoutException")?;
        self.c
            .extend([I32Eqz, If(EMPTY), get(error), Throw(TAG), End, End]);
        self.c.extend([get(accepted), RefIsNull, I32Eqz, If(EMPTY)]);
        self.request(event::ACCEPT, None)?;
        self.c.extend([LocalTee(slot), If(EMPTY)]);
        self.peer(slot, Some(get(accepted)))?;
        self.c.extend([I32Const(1), LocalSet(fresh), Else]);
        self.call(SOCKET, "close", "()V", [get(accepted)])?;
        self.c.extend([
            End,
            End,
            Block(EMPTY),
            Loop(EMPTY),
            get(slot),
            I32Eqz,
            If(EMPTY),
        ]);
        self.request(event::NEXT, None)?;
        self.c
            .extend([LocalSet(slot), End, get(slot), I32Eqz, BrIf(1)]);
        self.peer(slot, None)?;
        self.c.extend([LocalTee(peer), RefIsNull, BrIf(1)]);
        self.begin_try();
        let keep = self.exchange(peer, fresh)?;
        self.c.extend([get(keep), BrIf(2)]);
        // A single-operation peer and a failed peer are both retired.
        self.c.extend([RefNull(NULL_REF), Br(1)]);
        exceptions::close_catch(&mut self.c);
        let failure = self.object();
        self.c.extend([
            LocalTee(failure),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            get(failure),
        ]);
        self.is(IO)?;
        self.c
            .extend([I32Eqz, If(EMPTY), get(failure), Throw(TAG), End, End]);
        let data = self.single_byte(get(slot))?;
        self.request(event::DISCONNECT, Some(data))?;
        self.c.push(Drop);
        self.peer(slot, Some(null()))?;
        self.call(SOCKET, "close", "()V", [get(peer)])?;
        self.c.extend([
            End,
            I32Const(0),
            LocalSet(slot),
            I32Const(0),
            LocalSet(fresh),
            Br(0),
            End,
            End,
        ]);
        self.static_call("java/lang/Thread", "yield", "()V")
    }
    fn close(&mut self) -> Result<()> {
        self.save("closed", I32Const(1))?;
        self.request(event::CLOSE, None)?;
        self.c.push(Drop);
        self.read("listener")?;
        self.invoke(LISTENER, "close", "()V")?;
        let i = self.int();
        let socket = self.object();
        self.c
            .extend([Loop(EMPTY), get(i), I32Const(1), I32Add, LocalSet(i)]);
        self.peer(i, None)?;
        self.c
            .extend([LocalTee(socket), RefIsNull, I32Eqz, If(EMPTY)]);
        self.peer(i, Some(null()))?;
        self.call(SOCKET, "close", "()V", [get(socket)])?;
        self.c
            .extend([End, get(i), I32Const(32), I32LtS, BrIf(0), End]);
        Ok(())
    }
}
