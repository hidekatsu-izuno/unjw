// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.security.*;
import java.security.cert.Certificate;
import java.security.cert.CertificateException;
import java.util.*;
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

    static class Storage extends KeyStoreSpi {
        final KeyStoreSpi delegate;
        Storage(KeyStoreSpi delegate) { super(); this.delegate = delegate; }
        public Key engineGetKey(String alias, char[] password)
                throws NoSuchAlgorithmException, UnrecoverableKeyException {
            return delegate.engineGetKey(alias, password);
        }
        public Certificate[] engineGetCertificateChain(String alias) {
            return delegate.engineGetCertificateChain(alias);
        }
        public Certificate engineGetCertificate(String alias) { return delegate.engineGetCertificate(alias); }
        public Date engineGetCreationDate(String alias) { return delegate.engineGetCreationDate(alias); }
        public void engineSetKeyEntry(String alias, Key key, char[] password, Certificate[] chain)
                throws KeyStoreException {
            delegate.engineSetKeyEntry(alias, key, password, chain);
        }
        public void engineSetKeyEntry(String alias, byte[] key, Certificate[] chain) throws KeyStoreException {
            delegate.engineSetKeyEntry(alias, key, chain);
        }
        public void engineSetCertificateEntry(String alias, Certificate cert) throws KeyStoreException {
            delegate.engineSetCertificateEntry(alias, cert);
        }
        public void engineDeleteEntry(String alias) throws KeyStoreException {
            delegate.engineDeleteEntry(alias);
        }
        public Enumeration<String> engineAliases() { return delegate.engineAliases(); }
        public boolean engineContainsAlias(String alias) { return delegate.engineContainsAlias(alias); }
        public int engineSize() { return delegate.engineSize(); }
        public boolean engineIsKeyEntry(String alias) { return delegate.engineIsKeyEntry(alias); }
        public boolean engineIsCertificateEntry(String alias) {
            return delegate.engineIsCertificateEntry(alias);
        }
        public String engineGetCertificateAlias(Certificate cert) {
            return delegate.engineGetCertificateAlias(cert);
        }
        public void engineStore(OutputStream stream, char[] password)
                throws IOException, NoSuchAlgorithmException, CertificateException {
            delegate.engineStore(stream, password);
        }
        public void engineLoad(InputStream stream, char[] password)
                throws IOException, NoSuchAlgorithmException, CertificateException {
            delegate.engineLoad(stream, password);
        }
    }

    static class LocalStore extends KeyStore {
        LocalStore(Storage spi) throws KeyStoreException {
            super(spi, KeyStore.getInstance("PKCS12").getProvider(), "PKCS12");
        }
    }

    static class Deferred extends KeyStore.Builder {
        final KeyStore.Builder source;
        Deferred(KeyStore.Builder source) { super(); this.source = source; }
        public KeyStore getKeyStore() throws KeyStoreException { return source.getKeyStore(); }
        public KeyStore.ProtectionParameter getProtectionParameter(String name) throws KeyStoreException {
            return source.getProtectionParameter(name);
        }
    }

    @Test void defaultSpiEntryMethodsHonorTheBuilderLifecycle() throws Exception {
        var store = new LocalStore(new Storage(store()));
        store.load(null, null);
        var protection = new KeyStore.PasswordProtection("fixture".toCharArray());
        try {
            var builder = new Deferred(KeyStore.Builder.newInstance(store, protection));
            assertThrows(IllegalStateException.class, () -> builder.getProtectionParameter("entry"));
            var active = builder.getKeyStore();
            assertNull(active.getEntry("entry", protection));
            var key = KeyGenerator.getInstance("AES").generateKey();
            active.setEntry("entry", new KeyStore.SecretKeyEntry(key), builder.getProtectionParameter("entry"));
            assertTrue(active.entryInstanceOf("entry", KeyStore.SecretKeyEntry.class));
            var restored = (KeyStore.SecretKeyEntry) active.getEntry("entry", protection);
            assertEquals(key, restored.getSecretKey());
            active.deleteEntry("entry");
            assertEquals(0, active.size());
        } finally { protection.destroy(); }
    }
}
