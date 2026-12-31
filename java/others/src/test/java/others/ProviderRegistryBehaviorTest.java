// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.URI;
import java.security.*;
import java.security.spec.*;
import java.util.*;
import javax.crypto.KeyGenerator;
import javax.security.auth.Subject;
import javax.security.auth.callback.CallbackHandler;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ProviderRegistryBehaviorTest {
    private static class LocalProvider extends AuthProvider {
        @SuppressWarnings("deprecation")
        LocalProvider() { super("LocalFixture", 1.5, "JUnit attribute map"); }
        public void login(Subject subject, CallbackHandler callback) { throw new UnsupportedOperationException(); }
        public void logout() { throw new UnsupportedOperationException(); }
        public void setCallbackHandler(CallbackHandler callback) { throw new UnsupportedOperationException(); }
    }

    @Test void conditionalReplacementAndBulkUpdatesAreVisibleThroughReadOnlyViews() {
        Provider provider = new LocalProvider();
        assertTrue(provider.toString().contains("LocalFixture"));
        var entries = provider.entrySet();
        provider.put("fixture.label", "one");
        assertFalse(provider.replace("fixture.label", "two", "three"));
        assertTrue(provider.replace("fixture.label", "one", "two"));
        provider.replaceAll((name, value) -> name.equals("fixture.label") ? "changed" : value);
        var label = entries.stream().filter(e -> e.getKey().equals("fixture.label")).findFirst().orElseThrow();
        assertEquals("changed", label.getValue());
        assertThrows(UnsupportedOperationException.class, () -> label.setValue("invalid"));
        var snapshot = new HashMap<Object, Object>();
        provider.forEach(snapshot::put);
        assertEquals(provider, snapshot);
        assertEquals(snapshot.keySet(), new HashSet<>(Collections.list(provider.keys())));
        assertEquals(new HashSet<>(snapshot.values()), new HashSet<>(Collections.list(provider.elements())));
        provider.remove("fixture.label");
        assertFalse(entries.contains(label));
        assertEquals("changed", snapshot.get("fixture.label"));
    }

    @Test void domainConfigurationSnapshotsProtectionEntriesAndHasNoSinglePassword() {
        var password = new KeyStore.PasswordProtection("test".toCharArray());
        var map = new HashMap<String, KeyStore.ProtectionParameter>();
        map.put("first", password);
        var domain = new DomainLoadStoreParameter(URI.create("file:/example/domain"), map);
        map.clear();
        assertNull(domain.getProtectionParameter());
        assertSame(password, domain.getProtectionParams().get("first"));
        assertThrows(UnsupportedOperationException.class, () -> domain.getProtectionParams().clear());
    }

    @Test void encodedAttributesSurviveKeyEntryCopies() throws Exception {
        var attribute = new PKCS12Attribute("1.2.3.4", "demo");
        var copy = new PKCS12Attribute(attribute.getEncoded());
        assertEquals("1.2.3.4", copy.getName());
        assertEquals("1.2.3.4=demo", copy.toString());
        var values = new HashSet<KeyStore.Entry.Attribute>();
        values.add(attribute);
        var entry = new KeyStore.SecretKeyEntry(KeyGenerator.getInstance("AES").generateKey(), values);
        values.clear();
        assertEquals(Set.of(copy), entry.getAttributes());
        assertTrue(entry.toString().contains("AES"));
    }

    @Test void namesOfPssAndMaskParametersReflectTheSelectedDigest() {
        var mask = new MGF1ParameterSpec("SHA-384");
        var spec = new PSSParameterSpec("SHA-256", "MGF1", mask, 32, 1);
        assertTrue(mask.toString().contains("SHA-384"));
        assertTrue(spec.toString().contains("SHA-256"));
        assertTrue(spec.toString().contains("SHA-384"));
    }

    private static class Loader extends SecureClassLoader {
        Loader() { super(); }
        Loader(ClassLoader parent) { super(parent); }
        Loader(String name, ClassLoader parent) { super(name, parent); }
    }

    @Test void namedAndDefaultLoadersDelegateToTheirConfiguredParents() throws Exception {
        var standard = new Loader();
        assertSame(ClassLoader.getSystemClassLoader(), standard.getParent());
        var platform = new Loader(ClassLoader.getPlatformClassLoader());
        var child = new Loader("example", platform);
        assertEquals("example", child.getName());
        assertSame(platform, child.getParent());
        assertSame(java.sql.Date.class, child.loadClass("java.sql.Date"));
        assertThrows(ClassNotFoundException.class, () -> child.loadClass(getClass().getName()));
        assertSame(getClass(), standard.loadClass(getClass().getName()));
        assertThrows(IllegalArgumentException.class, () -> new Loader("", standard));
    }
}
