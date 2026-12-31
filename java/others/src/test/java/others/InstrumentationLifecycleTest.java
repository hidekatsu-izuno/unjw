// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.instrument.*;
import java.lang.module.ModuleFinder;
import java.nio.file.*;
import java.security.ProtectionDomain;
import java.util.*;
import java.util.jar.*;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

public class InstrumentationLifecycleTest {
    private static Instrumentation runtime;

    public static void premain(String options, Instrumentation instrumentation) {
        runtime = instrumentation;
    }

    static class Sample {
        int value() { return 42; }
    }

    static class Observer implements ClassFileTransformer {
        int visits;
        public byte[] transform(ClassLoader loader, String name, Class<?> prior,
                                ProtectionDomain domain, byte[] bytes) {
            if (prior == Sample.class) visits++;
            return null;
        }
    }

    private static void observeRetransformation() throws Exception {
        var sample = new Sample();
        var observer = new Observer();
        assertTrue(runtime.isRetransformClassesSupported());
        assertTrue(runtime.isNativeMethodPrefixSupported());
        assertThrows(IllegalArgumentException.class, () -> runtime.setNativeMethodPrefix(observer, "fixture_"));
        runtime.addTransformer(observer, true);
        try {
            runtime.setNativeMethodPrefix(observer, "fixture_");
            runtime.setNativeMethodPrefix(observer, null);
            runtime.retransformClasses(Sample.class);
            assertEquals(1, observer.visits);
            assertEquals(42, sample.value());
            assertThrows(UnmodifiableClassException.class, () -> runtime.retransformClasses(int.class));
        } finally { assertTrue(runtime.removeTransformer(observer)); }
        runtime.retransformClasses(Sample.class);
        assertEquals(1, observer.visits);
    }

    private static void checkReadEdge(Path dir) throws Exception {
        var source = Files.writeString(dir.resolve("module-info.java"), "module fixture.empty {}");
        var output = Files.createDirectory(dir.resolve("module"));
        assertEquals(0, ToolProvider.getSystemJavaCompiler().run(null, null, null, "-proc:none",
                "-d", output.toString(), source.toString()));
        var parent = ModuleLayer.boot();
        var config = parent.configuration().resolve(ModuleFinder.of(output), ModuleFinder.of(), Set.of("fixture.empty"));
        var controller = ModuleLayer.defineModulesWithOneLoader(config, List.of(parent), ClassLoader.getSystemClassLoader());
        var fixture = controller.layer().findModule("fixture.empty").orElseThrow();
        var logging = java.util.logging.Logger.class.getModule();
        assertFalse(fixture.canRead(logging));
        assertTrue(runtime.isModifiableModule(fixture));
        runtime.redefineModule(fixture, Set.of(logging), Map.of(), Map.of(), Set.of(), Map.of());
        assertTrue(fixture.canRead(logging));
        assertFalse(fixture.isNativeAccessEnabled());
        assertThrows(IllegalArgumentException.class, () -> controller.enableNativeAccess(logging));
        assertSame(controller, controller.enableNativeAccess(fixture));
        assertTrue(fixture.isNativeAccessEnabled());
    }

    public static void main(String[] args) throws Exception {
        observeRetransformation();
        checkReadEdge(Path.of(args[0]));
        System.out.println("probe complete");
    }

    @Test void observerAndModuleChangesAreConfinedToAnIsolatedVm(@TempDir Path dir) throws Exception {
        var manifest = new Manifest();
        var attrs = manifest.getMainAttributes();
        attrs.putValue("Manifest-Version", "1.0");
        attrs.putValue("Premain-Class", getClass().getName());
        attrs.putValue("Can-Retransform-Classes", "true");
        attrs.putValue("Can-Set-Native-Method-Prefix", "true");
        var jar = dir.resolve("observer.jar");
        String resource = getClass().getName().replace('.', '/') + ".class";
        try (var output = new JarOutputStream(Files.newOutputStream(jar), manifest);
             var input = getClass().getResourceAsStream("/" + resource)) {
            output.putNextEntry(new JarEntry(resource));
            input.transferTo(output);
            output.closeEntry();
        }
        IsolatedProbe.run(getClass(), dir, List.of(),
                List.of("-javaagent:" + jar, "--enable-native-access=ALL-UNNAMED"));
    }
}
