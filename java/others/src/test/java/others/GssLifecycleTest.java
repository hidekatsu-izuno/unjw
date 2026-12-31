// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.InetAddress;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.security.*;
import java.util.*;
import javax.security.auth.Subject;
import javax.security.auth.kerberos.*;
import org.ietf.jgss.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class GssLifecycleTest {
    static class Manager extends GSSManager {
        final GSSManager delegate;
        Manager() { super(); delegate = GSSManager.getInstance(); }
        public Oid[] getMechs() { return delegate.getMechs(); }
        public Oid[] getNamesForMech(Oid mech) throws GSSException { return delegate.getNamesForMech(mech); }
        public Oid[] getMechsForName(Oid type) { return delegate.getMechsForName(type); }
        public GSSName createName(String text, Oid type) throws GSSException { return delegate.createName(text, type); }
        public GSSName createName(byte[] data, Oid type) throws GSSException { return delegate.createName(data, type); }
        public GSSName createName(String text, Oid type, Oid mech) throws GSSException {
            return delegate.createName(text, type, mech);
        }
        public GSSName createName(byte[] data, Oid type, Oid mech) throws GSSException {
            return delegate.createName(data, type, mech);
        }
        public GSSCredential createCredential(int usage) throws GSSException { return delegate.createCredential(usage); }
        public GSSCredential createCredential(GSSName name, int lifetime, Oid mech, int usage) throws GSSException {
            return delegate.createCredential(name, lifetime, mech, usage);
        }
        public GSSCredential createCredential(GSSName name, int lifetime, Oid[] mechs, int usage) throws GSSException {
            return delegate.createCredential(name, lifetime, mechs, usage);
        }
        public GSSContext createContext(GSSName peer, Oid mech, GSSCredential cred, int lifetime) throws GSSException {
            return delegate.createContext(peer, mech, cred, lifetime);
        }
        public GSSContext createContext(GSSCredential cred) throws GSSException { return delegate.createContext(cred); }
        public GSSContext createContext(byte[] token) throws GSSException { return delegate.createContext(token); }
        public void addProviderAtFront(Provider provider, Oid mech) throws GSSException {
            delegate.addProviderAtFront(provider, mech);
        }
        public void addProviderAtEnd(Provider provider, Oid mech) throws GSSException {
            delegate.addProviderAtEnd(provider, mech);
        }
    }

    @Test void isolatedSubjectsProvideOnlyTheExplicitAcceptorKey(@TempDir Path dir) throws Exception {
        IsolatedProbe.run(GssLifecycleTest.class, dir, List.of(), List.of(
                "-Djavax.security.auth.useSubjectCredsOnly=true", "-Djava.security.krb5.realm=EXAMPLE.INVALID",
                "-Djava.security.krb5.kdc=127.0.0.1", "-Djava.security.krb5.conf=" + dir.resolve("absent.conf")));
    }

    public static void main(String[] args) throws Exception {
        GSSManager manager = new Manager();
        var krb = new Oid("1.2.840.113554.1.2.2");
        assertEquals("1.2.840.113554.1.2.2", krb.toString());
        var provider = Security.getProvider("SunJGSS");
        manager.addProviderAtEnd(provider, krb);
        manager.addProviderAtFront(provider, krb);
        assertEquals(1, Collections.frequency(Arrays.asList(manager.getMechs()), krb));
        String id = "service@EXAMPLE.INVALID";
        var name = manager.createName(id, GSSName.NT_USER_NAME);
        var explicit = manager.createName(id.getBytes(StandardCharsets.UTF_8), GSSName.NT_USER_NAME, krb);
        assertEquals(id, explicit.toString());
        assertTrue(name.equals((Object) explicit));
        assertEquals(name.hashCode(), explicit.hashCode());
        checkFailure(GSSException.NO_CONTEXT, () -> manager.createContext(new byte[0]));
        Subject.callAs(new Subject(), () -> {
            checkRequests(manager, name, krb);
            return null;
        });
        var principal = new KerberosPrincipal(id);
        var key = new KerberosKey(principal, new byte[16], 17, 1);
        var local = new Subject(false, Set.of(principal), Set.of(), Set.of(key));
        try {
            Subject.callAs(local, () -> {
                var acceptor = manager.createCredential(name, 0, krb, GSSCredential.ACCEPT_ONLY);
                try {
                    checkAcceptor(acceptor, name, krb);
                } finally { acceptor.dispose(); }
                assertThrows(IllegalStateException.class, acceptor::getUsage);
                var selected = manager.createCredential(name, 0, new Oid[]{krb}, GSSCredential.ACCEPT_ONLY);
                try { assertEquals(name, selected.getName()); }
                finally { selected.dispose(); }
                var all = manager.createCredential(GSSCredential.ACCEPT_ONLY);
                try { assertTrue(Arrays.asList(all.getMechs()).contains(krb)); }
                finally { all.dispose(); }
                return null;
            });
        } finally { key.destroy(); }
        System.out.println("probe complete");
    }

    static void checkAcceptor(GSSCredential cred, GSSName name, Oid krb) throws Exception {
        assertEquals(name, cred.getName());
        assertEquals(name, cred.getName(krb));
        assertEquals(GSSCredential.ACCEPT_ONLY, cred.getUsage());
        assertEquals(GSSCredential.ACCEPT_ONLY, cred.getUsage(krb));
        assertEquals(GSSCredential.INDEFINITE_LIFETIME, cred.getRemainingLifetime());
        assertEquals(cred.getRemainingLifetime(), cred.getRemainingAcceptLifetime(krb));
        assertTrue(cred.equals(cred));
        assertFalse(cred.equals(name));
        int hash = cred.hashCode();
        checkFailure(GSSException.BAD_MECH, () -> cred.getRemainingInitLifetime(krb));
        checkFailure(GSSException.DUPLICATE_ELEMENT, () -> cred.add(name, 0, 0, krb, GSSCredential.ACCEPT_ONLY));
        assertEquals(hash, cred.hashCode());
        assertArrayEquals(new Oid[]{krb}, cred.getMechs());
    }

    static void checkFailure(int expected, Executable call) {
        var ex = assertThrows(GSSException.class, call);
        assertEquals(expected, ex.getMajor(), ex::toString);
        assertFalse(ex.getMajorString().isBlank());
        assertTrue(ex.toString().contains(ex.getMessage()));
    }

    static void checkRequests(GSSManager manager, GSSName target, Oid mech) throws Exception {
        var context = manager.createContext(target, mech, null, 0);
        var client = InetAddress.getByAddress(new byte[]{127, 0, 0, 1});
        var server = InetAddress.getByAddress(new byte[]{127, 0, 0, 2});
        var binding = new ChannelBinding(client, server, new byte[]{3});
        assertEquals(client, binding.getInitiatorAddress());
        assertEquals(server, binding.getAcceptorAddress());
        context.setChannelBinding(binding);
        context.requestReplayDet(false);
        context.requestSequenceDet(false);
        context.requestAnonymity(true);
        context.requestConf(false);
        context.requestInteg(true);
        context.requestLifetime(60);
        assertFalse(context.getReplayDetState());
        assertFalse(context.getSequenceDetState());
        assertTrue(context.getAnonymityState());
        assertFalse(context.getConfState());
        assertTrue(context.getIntegState());
        assertFalse(context.isTransferable());
        assertFalse(context.isProtReady());
        assertEquals(target, context.getTargName());
        var prop = new MessageProp(0, true);
        var bytes = new byte[]{1, 2, 3};
        var input = new ByteArrayInputStream(bytes);
        var output = new ByteArrayOutputStream();
        checkFailure(GSSException.NO_CONTEXT, () -> context.getWrapSizeLimit(0, true, 1024));
        checkFailure(GSSException.NO_CONTEXT, () -> context.wrap(input, output, prop));
        checkFailure(GSSException.NO_CONTEXT, () -> context.unwrap(bytes, 0, 3, prop));
        checkFailure(GSSException.NO_CONTEXT, () -> context.unwrap(input, output, prop));
        checkFailure(GSSException.NO_CONTEXT, () -> context.getMIC(bytes, 0, 3, prop));
        checkFailure(GSSException.NO_CONTEXT, () -> context.getMIC(input, output, prop));
        checkFailure(GSSException.NO_CONTEXT, () -> context.verifyMIC(bytes, 0, 3, bytes, 0, 3, prop));
        checkFailure(GSSException.NO_CONTEXT, () -> context.verifyMIC(input, input, prop));
        checkFailure(GSSException.NO_CONTEXT, context::getDelegCred);
        // OpenJDK 25 dereferences the not-yet-created mechanism for these two queries.
        assertThrows(NullPointerException.class, context::getSrcName);
        assertThrows(NullPointerException.class, context::export);
        assertEquals(3, input.available());
        checkFailure(GSSException.NO_CRED, () -> context.initSecContext(new byte[0], 0, 0));
        checkFailure(GSSException.NO_CRED, () -> context.initSecContext(InputStream.nullInputStream(), output));
        assertEquals(0, output.size());
        assertFalse(context.isEstablished());
        context.dispose();
    }
}
