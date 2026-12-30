package unjw.management;

import java.io.*;
import java.net.*;
import java.rmi.*;
import java.rmi.dgc.*;
import java.rmi.server.*;
import java.util.*;
import javax.management.*;
import javax.management.remote.*;
import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLServerSocket;

/**
 * Optional JRMP endpoint for a local MBeanServerConnection. The application
 * owns the accept loop and supplies the access policy. The standard runtime
 * registry is never exported. Supply an SSLContext for mutual TLS.
 */
public final class RemoteJmxServer implements AutoCloseable {
    private final ServerSocket listener;
    private final JMXAuthenticator authenticator;
    private final MBeanServerConnection beans;
    // The guest retains the socket, credentials and MBean objects. Only
    // bounded primitive records cross the native boundary.
    // Events and callbacks in src/lib.rs. Negative responses carry a raw packet length.
    private static final int OPEN = 0, CLOSE = 1, HANDSHAKE = 3,
            OPERATION = 4, DISPATCH = 5, RESOLVE = 6, AUTHENTICATED = 7,
            RELEASE = 8, RENEW = 9, SUCCESS = 10, FAILURE = 11,
            BEGIN_ROUND = 12, ACCEPT = 13, NEXT = 14, DISCONNECT = 15, FILTER = 16;
    private static final int CALL = 3, ACK = 4, LIST = 5, LOOKUP = 6,
            CLEAN = 7, DIRTY = 8, VERSION = 9, AUTHENTICATE = 10,
            CONNECTION = 11, VOID = 12, DOMAIN = 13, DOMAINS = 14,
            COUNT = 15, ATTRIBUTE = 16, ATTRIBUTES = 17, REGISTERED = 18,
            INFO = 19, INSTANCE = 20, INSTANCE_OF = 21, QUERY_NAMES = 22,
            QUERY_BEANS = 23, READ_ONLY = 24, NOT_BOUND = 25, UNKNOWN = 26,
            EXPIRED = 27, UNSUPPORTED = 28;
    private static native long request(long handle, int event, byte[] input, byte[] output);
    private static final byte[] EMPTY = new byte[0];
    private final long handle;
    private final byte[] reply = new byte[1024];
    private final Map<Integer, Socket> peers = new HashMap<>();
    private volatile boolean closed;

    public RemoteJmxServer(InetAddress address, int port, MBeanServerConnection beans,
                           JMXAuthenticator authenticator) throws IOException {
        this(address, port, beans, authenticator, null);
    }

    /** A configured context protects both registry and JMX calls with mutual TLS. */
    public RemoteJmxServer(InetAddress address, int port, MBeanServerConnection beans,
                           JMXAuthenticator authenticator, SSLContext context) throws IOException {
        if (address.isAnyLocalAddress()) throw new IllegalArgumentException("Specify a concrete address");

        this.beans = Objects.requireNonNull(beans);
        this.authenticator = Objects.requireNonNull(authenticator);
        if (context == null) {
            this.listener = new ServerSocket(port, 32, address);
        } else {
            SSLServerSocket tls = (SSLServerSocket) context.getServerSocketFactory()
                    .createServerSocket(port, 32, address);
            try {
                tls.setNeedClientAuth(true);
                this.listener = tls;
            } catch (RuntimeException ex) {
                tls.close();
                throw ex;
            }
        }
        try {
            Record record = new Record();
            new ObjID().write(record);
            record.writeBoolean(context != null);
            record.writeUTF(address.getHostAddress());
            record.writeInt(listener.getLocalPort());
            handle = request(0, OPEN, record.bytes(), reply);
            if (handle == 0) throw new IOException("Cannot initialize remote-rmi");
        } catch (Throwable failure) {
            listener.close();
            throw failure;
        }
    }

    public int getPort() { return listener.getLocalPort(); }

    /** Run on an application-owned thread. Closing the listener ends the loop. */
    public void serve() throws IOException {
        while (!closed) serveOnce();
    }

    /** Process one round of JRMP calls, including reused connections.
     * Only one thread may run the accept loop. */
    public void serveOnce() throws IOException {
        Socket socket = null;
        try {
            listener.setSoTimeout((int)request(handle, BEGIN_ROUND, EMPTY, EMPTY));
            socket = listener.accept();
        } catch (SocketTimeoutException idle) {
            // A persistent connection can have another call waiting.
        } catch (SocketException ex) {
            if (closed) return;
            throw ex;
        }
        int slot = 0;
        if (socket != null) {
            synchronized (peers) {
                if (!closed) slot = (int)request(handle, ACCEPT, EMPTY, EMPTY);
                if (slot == 0) socket.close();
                else peers.put(slot, socket);
            }
        }
        if (slot == 0) slot = (int)request(handle, NEXT, EMPTY, EMPTY);
        for (; slot != 0; slot = (int)request(handle, NEXT, EMPTY, EMPTY)) {
            Socket peer;
            synchronized (peers) { peer = peers.get(slot); }
            if (peer == null) return;
            try {
                if (exchange(peer, peer == socket)) continue;
            } catch (IOException ex) {
                // Disconnect, incomplete frame or failed TLS handshake.
            }
            request(handle, DISCONNECT, new byte[]{(byte)slot}, EMPTY);
            synchronized (peers) { peers.remove(slot); }
            peer.close();
        }
        Thread.yield();
    }

    public void close() throws IOException {
        closed = true;
        request(handle, CLOSE, EMPTY, EMPTY);
        listener.close();
        synchronized (peers) {
            for (Socket peer : peers.values()) peer.close();
            peers.clear();
        }
    }

    private static final class Record extends DataOutputStream implements ObjectOutput {
        Record() { super(new ByteArrayOutputStream()); }
        byte[] bytes() { return ((ByteArrayOutputStream)out).toByteArray(); }
        public void writeObject(Object unused) throws IOException { throw new NotSerializableException(); }
    }

    private final class Input extends ObjectInputStream {
        Input(InputStream source) throws IOException {
            super(source);
            setObjectInputFilter(info -> {
                byte[] metrics = java.nio.ByteBuffer.allocate(32)
                        .putLong(info.depth()).putLong(info.references())
                        .putLong(info.arrayLength()).putLong(info.streamBytes()).array();
                return request(handle, FILTER, metrics, EMPTY) == 1
                        ? ObjectInputFilter.Status.UNDECIDED : ObjectInputFilter.Status.REJECTED;
            });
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

    private int step(int event, byte[] data) throws IOException {
        int result = (int)request(handle, event, data, reply);
        if (result == 0) throw new IOException("Invalid request or closed server");
        return result;
    }

    private boolean exchange(Socket peer, boolean first) throws IOException {
        DataInputStream in = new DataInputStream(peer.getInputStream());
        DataOutputStream out = new DataOutputStream(peer.getOutputStream());
        boolean stream = true;
        peer.setSoTimeout(5000);
        if (first) {
            Record hello = new Record();
            byte[] header = new byte[7];
            in.readFully(header);
            hello.write(header);
            hello.writeUTF(peer.getInetAddress().getHostAddress());
            hello.writeInt(peer.getPort());
            int response = step(HANDSHAKE, hello.bytes());
            stream = response < 0;
            if (stream) {
                out.write(reply, 0, -response);
                out.flush();
                in.readUTF();
                in.readInt();
            }
        }
        if (!first) peer.setSoTimeout(2);
        byte op;
        try { op = in.readByte(); }
        catch (SocketTimeoutException idle) { return !first; }
        peer.setSoTimeout(5000);
        int action = step(OPERATION, new byte[]{op});
        if (action < 0) out.write(reply, 0, -action);
        else if (action == ACK) UID.read(in);
        else if (action == CALL) call(in, out);
        else return false;
        out.flush();
        return stream;
    }

    private void call(InputStream source, OutputStream sink) throws IOException {
        Object value = null;
        int action = 0;
        boolean failed = false;
        try {
            Input in = new Input(source);
            byte[] header = new byte[34];
            in.readFully(header);
            action = step(DISPATCH, header);
            Record record = new Record();
            switch (action) {
                case LIST: value = new String[]{"jmxrmi"}; break;
                case LOOKUP:
                    record.writeUTF((String)in.readObject());
                    action = step(RESOLVE, record.bytes());
                    if (action == NOT_BOUND) throw new NotBoundException();
                    break;
                case CLEAN: case DIRTY:
                    ObjID[] ids = (ObjID[])in.readObject();
                    record.writeLong(in.readLong());
                    boolean clean = action == CLEAN;
                    VMID owner = clean ? (VMID)in.readObject() : ((Lease)in.readObject()).getVMID();
                    if (!clean && owner == null) owner = new VMID();
                    record.writeBoolean(clean && in.readBoolean());
                    record.writeUTF(owner.toString());
                    for (ObjID id : ids) id.write(record);
                    int result = step(clean ? RELEASE : RENEW, record.bytes());
                    if (clean) action = result;
                    else value = new Lease(owner, result);
                    break;
                case VERSION: value = "1.0"; break;
                case AUTHENTICATE:
                    if (authenticator.authenticate(in.readObject()) == null)
                        throw new SecurityException("Authentication failed");
                    new ObjID().write(record);
                    action = step(AUTHENTICATED, record.bytes());
                    break;
                case CONNECTION: value = new DataInputStream(new ByteArrayInputStream(reply)).readUTF(); break;
                case VOID: break;
                case READ_ONLY: throw new AccessException("Read-only registry");
                case UNKNOWN: throw new UnmarshalException("Unknown JRMP operation");
                case EXPIRED: throw new NoSuchObjectException("No such connection");
                case UNSUPPORTED: throw new UnsupportedOperationException("Unsupported JMX operation");
                default: value = bean(action, in);
            }
        } catch (Exception ex) {
            value = ex;
            failed = true;
        }
        if (!failed && action < 0) {
            sink.write(reply, 0, -action);
            return;
        }
        int length = step(failed ? FAILURE : SUCCESS, EMPTY);
        sink.write(reply[0]);
        Output out = new Output(sink);
        out.write(reply, 1, length - 1);
        if (!failed && (action == REGISTERED || action == INSTANCE_OF)) out.writeBoolean((Boolean)value);
        else if (failed || action != VOID) out.writeObject(value);
        out.flush();
    }

    private Object bean(int action, Input in) throws Exception {
        switch (action) {
            case DOMAIN: noSubject(in); return beans.getDefaultDomain();
            case DOMAINS: noSubject(in); return beans.getDomains();
            case COUNT: noSubject(in); return beans.getMBeanCount();
        }
        ObjectName name = (ObjectName)in.readObject();
        Object arg = null;
        switch (action) {
            case ATTRIBUTE: case ATTRIBUTES: case INSTANCE_OF: case QUERY_NAMES: case QUERY_BEANS:
                arg = in.readObject();
        }
        noSubject(in);
        switch (action) {
            case ATTRIBUTE: return beans.getAttribute(name, (String)arg);
            case ATTRIBUTES: return beans.getAttributes(name, (String[])arg);
            case REGISTERED: return beans.isRegistered(name);
            case INFO: return beans.getMBeanInfo(name);
            case INSTANCE: return beans.getObjectInstance(name);
            case INSTANCE_OF: return beans.isInstanceOf(name, (String)arg);
            case QUERY_NAMES: case QUERY_BEANS:
                // Never deserialize a nested query payload.
                if (arg != null && !new MarshalledObject<>(null).equals(arg))
                    throw new UnsupportedOperationException("QueryExp");
                return action == QUERY_NAMES ? beans.queryNames(name, null) : beans.queryMBeans(name, null);
            default: throw new UnsupportedOperationException();
        }
    }

    private static void noSubject(ObjectInputStream in) throws Exception {
        if (in.readObject() != null) throw new UnsupportedOperationException("Subject delegation");
    }
}
