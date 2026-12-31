// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.net.*;
import java.security.ProtectionDomain;
import java.util.*;
import java.util.jar.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
public class LoaderIsolationTest {
    public static class Payload {
        public static String label() { return "loaded"; }
    }

    static class Loader extends ClassLoader {
        Loader() { super(); }
        Class<?> define(byte[] bytes) { return defineClass(bytes, 0, bytes.length); }
        Class<?> define(String name, byte[] bytes, ProtectionDomain domain) {
            return defineClass(name, bytes, 0, bytes.length, domain);
        }
        Package lookup(String name) { return getPackage(name); }
        List<Package> visible() { return List.of(getPackages()); }
        void checkResource(String name) throws IOException {
            assertNotNull(getResource(name));
            assertNull(super.findResource(name));
            assertNull(super.findResource(null, name));
            assertNull(super.findResource("other.module", name));
            assertFalse(super.findResources(name).hasMoreElements());
        }
    }

    @Test void definingTheSameBytesInSeparateLoadersSeparatesIdentityAndPackages() throws Exception {
        String name = Payload.class.getName();
        String resource = name.replace('.', '/') + ".class";
        byte[] bytes;
        try (var in = Payload.class.getResourceAsStream("/" + resource)) {
            bytes = in.readAllBytes();
        }
        var left = new Loader();
        var right = new Loader();
        assertFalse(left.isRegisteredAsParallelCapable());
        left.checkResource(resource);
        var domain = new ProtectionDomain(null, null);
        var first = left.define(bytes);
        var second = right.define(name, bytes, domain);
        assertSame(domain, second.getProtectionDomain());
        assertEquals(name, first.getName());
        assertFalse(first.isAssignableFrom(second));
        assertSame(first, left.loadClass(name));
        assertEquals("loaded", second.getMethod("label").invoke(null));
        assertSame(first.getPackage(), left.lookup("others"));
        assertTrue(left.visible().contains(first.getPackage()));
        assertFalse(left.visible().contains(second.getPackage()));
        assertThrows(LinkageError.class, () -> left.define(bytes));
        assertThrows(NoClassDefFoundError.class, () -> new Loader().define("other.Name", bytes, domain));
    }

    @Test void manifestPackageSectionOverridesMainAttributesAndSealsToOrigin() throws Exception {
        var manifest = new Manifest();
        manifest.getMainAttributes().putValue("Specification-Title", "library");
        manifest.getMainAttributes().putValue("Implementation-Version", "1");
        var section = new Attributes();
        section.putValue("Implementation-Version", "2");
        section.putValue("Sealed", "true");
        manifest.getEntries().put("test/local/", section);
        URL origin = URI.create("file:/example.jar").toURL();
        class Archive extends URLClassLoader {
            Archive() { super(new URL[0]); }
            Package install() { return definePackage("test.local", manifest, origin); }
        }
        try (var loader = new Archive()) {
            var pkg = loader.install();
            assertEquals("library", pkg.getSpecificationTitle());
            assertEquals("2", pkg.getImplementationVersion());
            assertTrue(pkg.isSealed(origin));
            assertFalse(pkg.isSealed(URI.create("file:/other.jar").toURL()));
            assertThrows(IllegalArgumentException.class, loader::install);
        }
    }
}
