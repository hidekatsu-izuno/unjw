// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.file.Path;
import java.rmi.*;
import java.rmi.server.*;
import java.util.*;
import javax.rmi.ssl.SslRMIClientSocketFactory;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class RmiCallTest {
    static class DefaultExport extends UnicastRemoteObject implements RmiIdentityTest.Counter {
        int count;
        DefaultExport() throws RemoteException { super(); }
        public int increment() { return ++count; }
    }

    public static void main(String[] args) throws Exception {
        RMISocketFactory.setSocketFactory(new RmiIdentityTest.Local());
        var target = new DefaultExport();
        try {
            var remote = (RmiIdentityTest.Counter) RemoteObject.toStub(target);
            assertEquals(1, remote.increment());
            assertEquals(2, remote.increment());
        } finally { assertTrue(UnicastRemoteObject.unexportObject(target, true)); }
        assertThrows(NoSuchObjectException.class, () -> RemoteObject.toStub(target));
        System.out.println("probe complete");
    }

    @Test void defaultExportUsesTheProcessSocketFactory(@TempDir Path dir) throws Exception {
        IsolatedProbe.run(RmiCallTest.class, dir, List.of(), List.of());
    }

    @Test void sslFactoryKeysUseTheExactImplementationClass() {
        var first = new SslRMIClientSocketFactory();
        var second = new SslRMIClientSocketFactory();
        assertTrue(first.equals(second));
        assertEquals(first.hashCode(), second.hashCode());
        assertFalse(first.equals(new SslRMIClientSocketFactory() {}));
        assertEquals("endpoint", Map.of(first, "endpoint").get(second));
    }

    static class Dispatch implements Skeleton {
        public Operation[] getOperations() { return new Operation[]{new Operation("int increment()")}; }
        public void dispatch(Remote target, RemoteCall call, int operation, long hash) throws Exception {
            if (hash != 17) throw new SkeletonMismatchException("interface");
            if (operation != 0) throw new UnmarshalException("operation");
            int result = ((RmiIdentityTest.Counter) target).increment();
            call.getResultStream(true).writeInt(result);
        }
    }

    // Local transport for the legacy stub/skeleton protocol. Only an integer crosses the stream.
    static class Call implements RemoteCall {
        final Skeleton skeleton = new Dispatch();
        final Remote target;
        final List<String> steps = new ArrayList<>();
        final ByteArrayOutputStream response = new ByteArrayOutputStream();
        ObjectOutputStream output;
        ObjectInputStream input;
        Call(Remote target) { this.target = target; }
        public ObjectOutput getOutputStream() { throw new AssertionError("no arguments"); }
        public void releaseOutputStream() { steps.add("sent"); }
        public void executeCall() throws Exception {
            steps.add("dispatch");
            skeleton.dispatch(target, this, 0, 17);
            output.flush();
        }
        public ObjectOutput getResultStream(boolean success) throws IOException {
            assertTrue(success);
            steps.add("result");
            return output = new ObjectOutputStream(response);
        }
        public ObjectInput getInputStream() throws IOException {
            return input = new ObjectInputStream(new ByteArrayInputStream(response.toByteArray()));
        }
        public void releaseInputStream() throws IOException { input.close(); }
        public void done() throws IOException { output.close(); steps.add("done"); }
    }

    @Test void legacyDispatchRejectsMismatchesBeforeCallingTheTarget() throws Exception {
        var target = new RmiIdentityTest.Plain();
        var transport = new Call(target);
        Skeleton skeleton = transport.skeleton;
        assertEquals("int increment()", skeleton.getOperations()[0].toString());
        RemoteCall call = transport;
        assertThrows(SkeletonMismatchException.class, () -> skeleton.dispatch(target, call, 0, 99));
        assertThrows(UnmarshalException.class, () -> skeleton.dispatch(target, call, 1, 17));
        call.releaseOutputStream();
        call.executeCall();
        try { assertEquals(1, call.getInputStream().readInt()); }
        finally {
            call.releaseInputStream();
            call.done();
        }
        assertEquals(List.of("sent", "dispatch", "result", "done"), transport.steps);
    }
}
