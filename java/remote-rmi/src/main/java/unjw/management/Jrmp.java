package unjw.management;

import java.io.*;
import java.net.Socket;
import java.rmi.dgc.*;
import java.rmi.server.*;
import javax.management.ObjectName;

/** Single-port JRMP transport for the optional JMX server. */
final class Jrmp {
    static final Object VOID = new Object();
    private static final Object TRUE = new Object(), FALSE = new Object();

    // getAttribute returns a serialized object even for Boolean-valued attributes.
    static Object primitive(boolean value) { return value ? TRUE : FALSE; }

    private static final class Input extends ObjectInputStream {
        Input(InputStream source) throws IOException {
            super(source);
            setObjectInputFilter(info -> info.depth() > 12 || info.references() > 4096
                    || info.arrayLength() > 4096 || info.streamBytes() > 1048576
                    ? ObjectInputFilter.Status.REJECTED : ObjectInputFilter.Status.UNDECIDED);
        }
        protected Class<?> resolveClass(ObjectStreamClass desc) throws IOException {
            String name = desc.getName();
            for (Class<?> allowed : new Class<?>[]{ObjectName.class, String[].class, java.rmi.MarshalledObject.class,
                    ObjID[].class, ObjID.class, UID.class, VMID.class, Lease.class, byte[].class}) {
                if (allowed.getName().equals(name)) return allowed;
            }
            throw new InvalidClassException("Unsupported argument");
        }
        protected Class<?> resolveProxyClass(String[] names) throws IOException {
            throw new InvalidClassException("Unsupported proxy");
        }
    }

    private static final class Output extends ObjectOutputStream {
        Output(OutputStream sink) throws IOException { super(sink); }
        protected void annotateClass(Class<?> type) throws IOException { writeObject(null); }
    }

    static boolean exchange(RemoteJmxServer server, Socket peer, boolean first) throws IOException {
        DataInputStream in = new DataInputStream(peer.getInputStream());
        DataOutputStream out = new DataOutputStream(peer.getOutputStream());
        int protocol = 0x4b;
        peer.setSoTimeout(5000);
        if (first) {
            if (in.readInt() != 0x4a524d49 || in.readUnsignedShort() != 2) return false;
            protocol = in.readUnsignedByte();
            if (protocol == 0x4b) {
                out.writeByte(0x4e);
                out.writeUTF(peer.getInetAddress().getHostAddress());
                out.writeInt(peer.getPort());
                out.flush();
                in.readUTF();
                in.readInt();
            } else if (protocol != 0x4c) return false;
        }
        int op;
        if (!first) peer.setSoTimeout(2);
        try { op = in.readUnsignedByte(); }
        catch (java.net.SocketTimeoutException idle) { return !first; }
        peer.setSoTimeout(5000);
        if (op == 0x52) { out.writeByte(0x53); out.flush(); }
        else if (op == 0x54) UID.read(in);
        else if (op == 0x50) call(server, in, out);
        else return false;
        return protocol == 0x4b;
    }

    private static void call(RemoteJmxServer server, DataInputStream in, DataOutputStream out) throws IOException {
        Object value;
        boolean success;
        try {
            value = server.dispatch(new Input(in));
            success = true;
        } catch (Exception ex) {
            value = ex;
            success = false;
        }
        out.writeByte(0x51);
        Output result = new Output(out);
        result.writeByte(success ? 1 : 2);
        new UID((short)0).write(result);
        if (value instanceof Stub) {
            result.flush();
            ((Stub)value).write(out);
        } else if (value == VOID) {
            result.flush();
        } else if (value == TRUE || value == FALSE) {
            result.writeBoolean(value == TRUE);
            result.flush();
        } else {
            result.writeObject(value);
            result.flush();
        }
        out.flush();
    }

    private static final class StubOutput extends DataOutputStream implements ObjectOutput {
        StubOutput(OutputStream out) { super(out); }
        public void writeObject(Object value) throws IOException { throw new NotSerializableException(); }
    }

    // Emit the standard JDK stub descriptor without linking sun.rmi classes.
    static final class Stub {
        private final String host;
        private final int port;
        private final ObjID id;
        private final boolean server;
        private final boolean tls;
        Stub(String host, int port, ObjID id, boolean server, boolean tls) {
            this.host = host;
            this.port = port;
            this.id = id;
            this.server = server;
            this.tls = tls;
        }
        void write(DataOutputStream out) throws IOException {
            out.writeByte(0x73);
            descriptor(out, "javax.management.remote.rmi." +
                    (server ? "RMIServerImpl_Stub" : "RMIConnectionImpl_Stub"), 2L, 2);
            descriptor(out, "java.rmi.server.RemoteStub", 0xe9fedcc98be1651aL, 2);
            descriptor(out, "java.rmi.server.RemoteObject", 0xd361b4910c61331eL, 3);
            out.writeByte(0x70);
            ByteArrayOutputStream block = new ByteArrayOutputStream();
            StubOutput data = new StubOutput(block);
            data.writeUTF(tls ? "UnicastRef2" : "UnicastRef");
            if (tls) data.writeByte(1);
            data.writeUTF(host);
            data.writeInt(port);
            if (tls) {
                writeBlock(out, block);
                block.reset();
                out.writeByte(0x73);
                descriptor(out, "javax.rmi.ssl.SslRMIClientSocketFactory", 0x8caab4bb8185250fL, 2);
                out.writeByte(0x70);
            }
            id.write(data);
            data.writeBoolean(false);
            writeBlock(out, block);
            out.writeByte(0x78);
        }
        private static void writeBlock(DataOutputStream out, ByteArrayOutputStream block)
                throws IOException {
            if (block.size() <= 255) {
                out.writeByte(0x77);
                out.writeByte(block.size());
            } else {
                out.writeByte(0x7a);
                out.writeInt(block.size());
            }
            out.write(block.toByteArray());
        }
        private static void descriptor(DataOutputStream out, String name, long uid, int flags)
                throws IOException {
            out.writeByte(0x72);
            out.writeUTF(name);
            out.writeLong(uid);
            out.writeByte(flags);
            out.writeShort(0);
            out.writeByte(0x70);
            out.writeByte(0x78);
        }
    }
}
