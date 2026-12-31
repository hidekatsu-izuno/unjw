// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.InetAddress;
import java.nio.file.Path;
import java.util.Date;
import javax.security.auth.Refreshable;
import javax.security.auth.RefreshFailedException;
import javax.security.auth.kerberos.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class KerberosValueTest {
    private final KerberosPrincipal client = new KerberosPrincipal("reader@EXAMPLE.INVALID");
    private final KerberosPrincipal server = new KerberosPrincipal("service@EXAMPLE.INVALID");

    private KerberosTicket ticket(byte[] encoding, boolean[] flags, InetAddress[] addresses) {
        return new KerberosTicket(encoding, client, server, new byte[16], 17, flags,
                new Date(1000), new Date(2000), new Date(3000), new Date(4000), addresses);
    }

    @Test void copiesPreserveTicketStateUntilDestruction() throws Exception {
        var bytes = new byte[]{4, 5, 6};
        var flags = new boolean[32];
        flags[4] = flags[6] = flags[8] = flags[9] = true;
        var addresses = new InetAddress[]{InetAddress.getLoopbackAddress()};
        var original = ticket(bytes, flags, addresses);
        var copy = ticket(bytes, flags, addresses);
        bytes[0] = 1;
        flags[4] = false;
        addresses[0] = null;
        assertTrue(original.isProxy());
        assertTrue(original.isPostdated());
        assertTrue(original.isRenewable());
        assertTrue(original.isInitial());
        original.getEncoded()[1] = 0;
        original.getClientAddresses()[0] = null;
        assertEquals(InetAddress.getLoopbackAddress(), original.getClientAddresses()[0]);
        assertArrayEquals(new byte[]{4, 5, 6}, original.getEncoded());
        assertTrue(original.equals(copy));
        assertEquals(original.hashCode(), copy.hashCode());
        assertTrue(original.toString().contains("Client Principal = " + client));
        Refreshable expired = original;
        assertFalse(expired.isCurrent());
        assertThrows(RefreshFailedException.class, expired::refresh);
        original.destroy();
        assertFalse(original.equals(copy));
        assertEquals("Destroyed KerberosTicket", original.toString());
        assertThrows(IllegalStateException.class, original::getEncoded);
        assertNull(original.getClientAddresses());
        assertTrue(copy.isProxy());
        copy.destroy();
    }

    @Test void keyIdentityIncludesPrincipalVersionAndType() throws Exception {
        byte[] sample = new byte[16];
        var key = new KerberosKey(client, sample, 17, 3);
        var raw = new EncryptionKey(sample, 17);
        sample[0] = 1;
        assertEquals("RAW", key.getFormat());
        assertEquals("aes128-cts-hmac-sha1-96", raw.getAlgorithm());
        assertTrue(key.equals(new KerberosKey(client, new byte[16], 17, 3)));
        assertFalse(key.equals(new KerberosKey(client, new byte[16], 17, 4)));
        assertFalse(key.equals(new KerberosKey(server, new byte[16], 17, 3)));
        assertTrue(raw.equals(new EncryptionKey(new byte[16], 17)));
        assertFalse(raw.equals(new EncryptionKey(sample, 17)));
        assertTrue(key.toString().contains(client.getName()));
        assertTrue(raw.toString().startsWith("EncryptionKey: "));
        key.destroy();
        raw.destroy();
        assertThrows(IllegalStateException.class, key::getFormat);
        assertThrows(IllegalStateException.class, raw::getAlgorithm);
        assertEquals("Destroyed KerberosKey", key.toString());
        assertEquals("Destroyed EncryptionKey", raw.toString());
    }

    @Test void credentialMessageCopiesPayloadAndTracksDirection() throws Exception {
        var bytes = new byte[]{1, 2};
        var message = new KerberosCredMessage(client, server, bytes);
        assertEquals(client, message.getSender());
        assertEquals(server, message.getRecipient());
        assertFalse(message.equals(new KerberosCredMessage(server, client, bytes)));
        bytes[0] = 0;
        assertTrue(message.equals(new KerberosCredMessage(client, server, new byte[]{1, 2})));
        assertEquals("KRB_CRED from " + client + " to " + server, message.toString());
        message.destroy();
        assertEquals("Destroyed KerberosCredMessage", message.toString());
        assertThrows(IllegalStateException.class, message::getEncoded);
    }

    @Test void bindingIsPartOfKeyTabIdentityEvenWithoutAFile(@TempDir Path dir) {
        var file = dir.resolve("absent.keytab").toFile();
        var bound = KeyTab.getInstance(client, file);
        var same = KeyTab.getInstance(client, file);
        assertTrue(bound.equals(same));
        assertEquals(bound.hashCode(), same.hashCode());
        assertFalse(bound.equals(KeyTab.getUnboundInstance(file)));
        assertFalse(bound.equals(KeyTab.getInstance(server, file)));
        assertEquals(file + " for " + client, bound.toString());
        assertFalse(bound.exists());
        assertEquals(0, bound.getKeys(server).length);
    }
}
