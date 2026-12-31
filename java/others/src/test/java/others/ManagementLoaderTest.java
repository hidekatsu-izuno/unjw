// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.classfile.ClassFile;
import java.lang.constant.ClassDesc;
import java.rmi.server.RMIClassLoaderSpi;
import javax.management.*;
import javax.management.loading.PrivateClassLoader;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"deprecation", "removal"})
public class ManagementLoaderTest {
    private static final String SAMPLE = "example.RepositoryEntry";
    public interface LoaderMBean { int getLoads(); }

    public static class Loader extends ClassLoader implements LoaderMBean {
        int loads;
        public int getLoads() { return loads; }
        protected Class<?> findClass(String name) throws ClassNotFoundException {
            if (!name.equals(SAMPLE)) throw new ClassNotFoundException(name);
            byte[] bytes = ClassFile.of().build(ClassDesc.of(name), builder -> {});
            loads++;
            return defineClass(name, bytes, 0, bytes.length);
        }
    }
    public static class Hidden extends Loader implements PrivateClassLoader {}

    static class Repository extends DefaultLoaderRepository {
        final ClassLoader excluded;
        Repository(ClassLoader excluded) { super(); this.excluded = excluded; }
        Class<?> resolve(String name) throws ClassNotFoundException {
            return loadClassWithout(excluded, name);
        }
    }

    @Test void privateLoaderIsAddressableByNameButExcludedFromRepositorySearch() throws Exception {
        var server = MBeanServerFactory.createMBeanServer();
        try {
            var hidden = new ObjectName("demo:type=Loader,id=private");
            var ordinary = new ObjectName("demo:type=Loader,id=public");
            server.registerMBean(new Hidden(), hidden);
            var loader = new Loader();
            server.registerMBean(loader, ordinary);
            var named = InvocationEvidence.observed(PrivateClassLoader.class, server.getClassLoader(hidden));
            var local = ((ClassLoader) named).loadClass(SAMPLE);
            assertSame(named, local.getClassLoader());
            var shared = new Repository(null).resolve(SAMPLE);
            assertSame(loader, shared.getClassLoader());
            assertNotSame(local, shared);
            assertThrows(ClassNotFoundException.class,
                    () -> new Repository(loader).resolve(SAMPLE));
            assertEquals(1, loader.getLoads());
        } finally {
            MBeanServerFactory.releaseMBeanServer(server);
        }
    }

    @Test void creationPermissionImpliesNewServerButNotRelease() {
        var create = new MBeanServerPermission("createMBeanServer", "");
        assertTrue(create.implies(new MBeanServerPermission("newMBeanServer", null)));
        assertFalse(create.implies(new MBeanServerPermission("releaseMBeanServer", null)));
        assertThrows(IllegalArgumentException.class, () -> new MBeanServerPermission("*", "write"));
    }

    static class LocalOnly extends RMIClassLoaderSpi {
        private final Loader loader = new Loader();
        LocalOnly() { super(); }
        public ClassLoader getClassLoader(String source) throws java.net.MalformedURLException {
            if (!"local".equals(source)) throw new java.net.MalformedURLException(source);
            return loader;
        }
        public Class<?> loadClass(String source, String name, ClassLoader fallback)
                throws ClassNotFoundException, java.net.MalformedURLException {
            return getClassLoader(source).loadClass(name);
        }
        public Class<?> loadProxyClass(String source, String[] interfaces, ClassLoader fallback) {
            throw new UnsupportedOperationException();
        }
        public String getClassAnnotation(Class<?> type) { return type.getClassLoader() == loader ? "local" : null; }
    }

    @Test void localCodebaseUsesTheSelectedLoaderAndRejectsUnknownSources() throws Exception {
        RMIClassLoaderSpi provider = new LocalOnly();
        var type = provider.loadClass("local", SAMPLE, null);
        assertSame(type.getClassLoader(), provider.getClassLoader(provider.getClassAnnotation(type)));
        assertNull(provider.getClassAnnotation(String.class));
        assertThrows(java.net.MalformedURLException.class, () -> provider.getClassLoader("unknown"));
    }
}
