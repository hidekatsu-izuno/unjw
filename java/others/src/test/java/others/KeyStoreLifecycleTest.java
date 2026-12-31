// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.security.KeyStore;
import java.security.KeyStoreException;
import java.security.KeyStoreSpi;
import java.util.Collections;
import javax.crypto.KeyGenerator;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class KeyStoreLifecycleTest {
    private static KeyStoreSpi store() throws Exception {
        var service = KeyStore.getInstance("PKCS12").getProvider().getService("KeyStore", "PKCS12");
        return (KeyStoreSpi) service.newInstance(null);
    }

    @Test
    void storedSecretSurvivesSerializationAndDeletionIsLocalToOneStore() throws Exception {
        var source = store();
        char[] password = "test-only".toCharArray();
        source.engineLoad(null, password);
        assertEquals(0, source.engineSize());
        var key = KeyGenerator.getInstance("AES").generateKey();
        source.engineSetKeyEntry("entry", key, password, null);
        assertTrue(source.engineContainsAlias("entry"));
        assertTrue(source.engineIsKeyEntry("entry"));
        assertFalse(source.engineIsCertificateEntry("entry"));
        assertNull(source.engineGetCertificate("entry"));
        assertNull(source.engineGetCertificateChain("entry"));
        assertNotNull(source.engineGetCreationDate("entry"));
        assertEquals(Collections.singletonList("entry"), Collections.list(source.engineAliases()));
        var encoded = new ByteArrayOutputStream();
        source.engineStore(encoded, password);
        assertTrue(encoded.size() > 0);
        var copy = store();
        copy.engineLoad(new ByteArrayInputStream(encoded.toByteArray()), password);
        assertEquals(key, copy.engineGetKey("entry", password));
        copy.engineDeleteEntry("entry");
        assertEquals(0, copy.engineSize());
        assertNull(copy.engineGetKey("entry", password));
        assertEquals(1, source.engineSize());
        assertThrows(KeyStoreException.class,
                () -> source.engineSetKeyEntry("other", new byte[]{1, 2, 3}, null));
        assertFalse(source.engineContainsAlias("other"));
    }
}
