import java.io.Serializable;
import java.rmi.*;
import java.rmi.server.UnicastRemoteObject;

public class RmiValueProbe {
    public static class Box implements Serializable {
        private static final long serialVersionUID = 1L;
        int[] data = {4};
        Box self = this;
    }

    public static class Problem extends Exception {
        private static final long serialVersionUID = 1L;
        final Box payload;
        final Object other;
        Problem(Box payload, Object other) {
            super("problem", new IllegalStateException("cause"));
            this.payload = payload;
            this.other = other;
        }
    }

    public static class Replacement extends RuntimeException {
        private static final long serialVersionUID = 1L;
        private Object readResolve() { return "invalid"; }
    }

    public static class Unpublished implements Remote, Serializable {
        private static final long serialVersionUID = 1L;
        int value = 12;
    }

    public static class Envelope implements Serializable {
        private static final long serialVersionUID = 1L;
        Echo callback;
        Echo[] repeated;
        Envelope cycle;
        Envelope(Echo callback) {
            this.callback = callback;
            repeated = new Echo[] {callback, null, callback};
            cycle = this;
        }
        boolean valid() {
            return cycle == this && callback == repeated[0]
                    && repeated[1] == null && callback == repeated[2]
                    && java.lang.reflect.Proxy.isProxyClass(callback.getClass());
        }
    }

    public interface Echo extends Remote {
        Envelope route(Envelope request) throws RemoteException;
        void replace() throws RemoteException;
        int checked(boolean broken) throws RemoteException, Problem;
        Box change(int delta, Box a, Box b, Object missing) throws RemoteException;
        Object echo(Object value) throws RemoteException;
        void fail(boolean error) throws RemoteException;
        Echo remote(Echo callback) throws RemoteException;
    }

    public static class Service implements Echo {
        public Envelope route(Envelope request) throws RemoteException {
            if (!request.valid()) throw new AssertionError("invalid request");
            if (!"callback".equals(request.callback.echo("callback"))) throw new AssertionError();
            retained = request.callback;
            return new Envelope(this);
        }
        public void replace() { throw new Replacement(); }
        Echo retained;
        Problem problem;
        public int checked(boolean broken) throws Problem {
            Box box = new Box();
            problem = new Problem(box, broken ? new Object() : box);
            IllegalStateException suppressed = new IllegalStateException("suppressed");
            problem.addSuppressed(suppressed);
            suppressed.addSuppressed(problem);
            throw problem;
        }
        Box saved;
        int calls;
        public Box change(int delta, Box a, Box b, Object missing) {
            if (a != b || a.self != a || missing != null) throw new AssertionError();
            saved = b;
            a.data[0] += delta;
            return b;
        }
        public void fail(boolean error) throws RemoteException {
            if (error) throw new AssertionError("error");
            throw new RemoteException("remote");
        }
        public Object echo(Object value) {
            calls++;
            return value == null ? new Object() : value;
        }
        public Echo remote(Echo callback) {
            if (callback == this) throw new AssertionError();
            return this;
        }
    }

    static int frames(Throwable error, String method) {
        int count = 0;
        for (StackTraceElement frame : error.getStackTrace()) {
            if (frame.getMethodName().equals(method)) count++;
        }
        return count;
    }

    public static void main(String[] args) throws Exception {
        String flag = "sun.rmi.server.suppressStackTraces";
        boolean suppress = args.length > 0 && Boolean.parseBoolean(args[0]);
        if (suppress) System.setProperty(flag, "true");
        Service server = new Service();
        Echo stub = (Echo) UnicastRemoteObject.exportObject(server, 0);
        try {
            System.setProperty(flag, Boolean.toString(!suppress));
            Box original = new Box();
            Box result = stub.change(3, original, original, null);
            System.out.println(original.data[0]);
            System.out.println(result.data[0]);
            System.out.println(result.self == result);
            result.data[0] = 42;
            System.out.println(server.saved.data[0]);
            System.out.println(stub.remote(server).equals(stub));
            Echo returned = stub.remote(stub);
            System.out.println(returned.equals(stub));
            try { stub.echo(new Object()); }
            catch (MarshalException expected) { System.out.println("bad argument"); }
            System.out.println(server.calls);
            try { stub.echo(null); }
            catch (UnmarshalException expected) {
                System.out.println(expected.getCause() instanceof java.io.WriteAbortedException);
                System.out.println(expected.getCause().getCause() instanceof java.io.NotSerializableException);
            }
            System.out.println(server.calls);
            System.out.println(stub.echo("ok"));
            try { stub.checked(false); }
            catch (Problem ex) {
                System.out.println(ex != server.problem);
                System.out.println(frames(ex, "main"));
                System.out.println(frames(ex, "checked"));
                for (StackTraceElement frame : ex.getStackTrace()) {
                    if (!frame.getMethodName().equals("checked")) continue;
                    System.out.println(frame.getClassName().equals(Service.class.getName()));
                    System.out.println(frame.getClassName().equals(stub.getClass().getName()));
                }
                System.out.println(frames(ex.getCause(), "main"));
                System.out.println(frames(ex.getCause(), "checked"));
                Throwable nested = ex.getSuppressed()[0];
                if (nested.getSuppressed()[0] != ex) throw new AssertionError("lost cycle");
                // JDK-8144968: the reference JDK retains this server frame.
                int expected = suppress && args.length == 1 ? 0 : 1;
                if (frames(nested, "checked") != expected) throw new AssertionError("suppressed trace");
                System.out.println(server.problem.getStackTrace().length == 0);
                System.out.println(server.problem.getCause().getStackTrace().length == 0);
                System.out.println(frames(server.problem, "main"));
                System.out.println(ex.getCause() != server.problem.getCause());
                System.out.println(ex.getCause().getMessage());
                System.out.println(ex.payload == ex.other);
                ex.payload.data[0] = 10;
                System.out.println(server.problem.payload.data[0]);
            }
            try { stub.checked(true); }
            catch (UnmarshalException ex) {
                System.out.println(ex.getCause() instanceof java.io.WriteAbortedException);
                System.out.println(ex.getCause().getCause() instanceof java.io.NotSerializableException);
            }
            Service callback = new Service();
            Echo client = (Echo) UnicastRemoteObject.exportObject(callback, 0);
            try {
                Envelope request = new Envelope(callback);
                Envelope reply = stub.route(request);
                System.out.println(request.callback == callback);
                System.out.println(reply.valid());
                System.out.println(reply.callback.equals(stub));
                System.out.println(reply.callback.echo("reply"));
                System.out.println(stub.route(new Envelope(client)).valid());
                System.out.println(callback.calls);
            } finally {
                UnicastRemoteObject.unexportObject(callback, true);
            }
            try { server.retained.echo("stale"); }
            catch (NoSuchObjectException expected) { System.out.println("revoked callback"); }
            Unpublished unpublished = new Unpublished();
            Unpublished copied = (Unpublished) stub.echo(unpublished);
            System.out.println(copied != unpublished);
            System.out.println(copied.value);
            try { stub.replace(); }
            catch (UnmarshalException ex) { System.out.println(ex.getMessage()); }
            try { stub.fail(false); }
            catch (ServerException ex) {
                System.out.println(ex.getCause().getMessage());
                System.out.println(frames(ex, "main"));
                System.out.println(frames(ex.getCause(), "fail"));
            }
            try { stub.fail(true); }
            catch (ServerError ex) {
                System.out.println(ex.getCause().getMessage());
                System.out.println(frames(ex, "main"));
                System.out.println(frames(ex.getCause(), "fail"));
            }
        } finally {
            UnicastRemoteObject.unexportObject(server, true);
        }
    }
}
