// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import java.rmi.*;
import java.rmi.dgc.VMID;
import java.rmi.registry.*;
import java.rmi.server.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
public class RmiIdentityTest {
    static class Ref extends RemoteObject {
        Ref() { super(); }
        Ref(RemoteRef ref) { super(ref); }
    }

    @Test void registryReferencesCompareByEndpointWithoutConnecting() throws Exception {
        var defaultRegistry = (RemoteObject) LocateRegistry.getRegistry();
        var same = (RemoteObject) LocateRegistry.getRegistry(Registry.REGISTRY_PORT);
        var other = (RemoteObject) LocateRegistry.getRegistry(Registry.REGISTRY_PORT + 1);
        var loopback = (RemoteObject) LocateRegistry.getRegistry("127.0.0.1");
        assertTrue(loopback.toString().contains("127.0.0.1:" + Registry.REGISTRY_PORT));
        RemoteRef ref = defaultRegistry.getRef();
        assertTrue(ref.remoteEquals(same.getRef()));
        assertFalse(ref.remoteEquals(other.getRef()));
        assertEquals(ref.remoteHashCode(), same.getRef().remoteHashCode());
        assertEquals("UnicastRef", ref.getRefClass(null));
        RemoteObject empty = new Ref();
        RemoteObject wrapper = new Ref(ref);
        assertSame(ref, wrapper.getRef());
        assertEquals(empty.toString() + "[" + ref.remoteToString() + "]", wrapper.toString());
        assertEquals(wrapper, same);
        assertNotEquals(empty, new Ref());
    }

    @Test void identifierSurvivesSerializationAndDistinguishesLogSources() throws Exception {
        var vm = new VMID();
        assertTrue(VMID.isUnique());
        var bytes = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(vm); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            var copy = assertInstanceOf(VMID.class, in.readObject());
            assertEquals(vm, copy);
            assertEquals(vm.hashCode(), copy.hashCode());
            assertNotEquals(vm, new VMID());
        }
        var source = new UID((short) 15).toString();
        assertEquals("0:0:f", source);
        assertEquals(source, LogStream.log(source).toString());
        var object = new ObjID(ObjID.REGISTRY_ID);
        assertTrue(object.toString().endsWith("0]"));
        assertNotEquals(object.toString(), new ObjID(ObjID.DGC_ID).toString());
    }

    public interface Counter extends Remote { int increment() throws RemoteException; }

    static class Local extends RMISocketFactory implements Serializable {
        Local() { super(); }
        public Socket createSocket(String host, int port) throws IOException {
            return new Socket(InetAddress.getLoopbackAddress(), port);
        }
        public ServerSocket createServerSocket(int port) throws IOException {
            return new ServerSocket(port, 0, InetAddress.getLoopbackAddress());
        }
        public boolean equals(Object other) { return other instanceof Local; }
        public int hashCode() { return Local.class.hashCode(); }
    }

    static class Exported extends UnicastRemoteObject implements Counter, Cloneable {
        int value;
        Exported(Local sockets) throws RemoteException { super(0, sockets, sockets); }
        public synchronized int increment() { return ++value; }
    }

    @Test void cloneReexportsAnIndependentRemoteObject() throws Exception {
        var source = new Exported(new Local());
        try {
            Counter first = (Counter) InvocationEvidence.observed(Remote.class, RemoteObject.toStub(source));
            assertEquals(1, first.increment());
            var clone = (Exported) source.clone();
            try {
                Counter second = (Counter) RemoteObject.toStub(clone);
                assertNotEquals(first, second);
                assertEquals(2, second.increment());
                assertEquals(2, first.increment());
                assertEquals(3, first.increment());
                assertEquals(2, clone.value);
            } finally {
                UnicastRemoteObject.unexportObject(clone, true);
            }
        } finally {
            UnicastRemoteObject.unexportObject(source, true);
        }
    }

    static class Plain extends RemoteServer implements Counter {
        int value;
        Plain() { super(); }
        public synchronized int increment() { return ++value; }
    }

    @Test void unexportInvalidatesTheOldStub() throws Exception {
        var target = new Plain();
        var local = new Local();
        Counter client = (Counter) UnicastRemoteObject.exportObject(target, 0, local, local,
                ObjectInputFilter.Config.createFilter("maxdepth=4"));
        try {
            assertEquals(1, client.increment());
        } finally {
            UnicastRemoteObject.unexportObject(target, true);
        }
        assertThrows(NoSuchObjectException.class, client::increment);
    }
}
