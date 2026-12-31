// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.lang.module.*;
import java.lang.module.ModuleDescriptor.*;
import java.lang.reflect.AccessFlag;
import java.lang.reflect.AccessFlag.Location;
import java.lang.reflect.ClassFileFormatVersion;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ModuleResolutionTest {
    private ModuleDescriptor example() {
        return ModuleDescriptor.newModule("demo.app")
                .requires(Set.of(Requires.Modifier.TRANSITIVE), "demo.core", Version.parse("3.1"))
                .exports(Set.of(Exports.Modifier.SYNTHETIC), "demo.api")
                .opens(Set.of(Opens.Modifier.MANDATED), "demo.data")
                .provides("demo.api.Source", List.of("demo.impl.Local"))
                .build();
    }

    private Requires dependency(ModuleDescriptor module) {
        return module.requires().stream().filter(r -> r.name().equals("demo.core")).findFirst().orElseThrow();
    }

    @Test void directivesSurviveRebuildingAndCannotBeAddedTwice() {
        var original = example();
        var requires = dependency(original);
        var exports = original.exports().iterator().next();
        var opens = original.opens().iterator().next();
        var provides = original.provides().iterator().next();
        var builder = ModuleDescriptor.newModule(original.name())
                .requires(requires).exports(exports).opens(opens).provides(provides);
        assertThrows(IllegalStateException.class, () -> builder.requires(requires));
        assertThrows(IllegalStateException.class, () -> builder.opens(opens));
        assertThrows(IllegalStateException.class, () -> builder.provides(provides));
        assertEquals(original, builder.build());
        assertEquals(Set.of(AccessFlag.TRANSITIVE), requires.accessFlags());
        assertEquals("3.1", requires.rawCompiledVersion().orElseThrow());
        assertEquals(Set.of(Exports.Modifier.SYNTHETIC), exports.modifiers());
        assertEquals(Set.of(AccessFlag.SYNTHETIC), exports.accessFlags());
        assertEquals(Set.of(Opens.Modifier.MANDATED), opens.modifiers());
        assertEquals(Set.of(AccessFlag.MANDATED), opens.accessFlags());
        assertEquals("demo.data", opens.source());
        assertTrue(opens.targets().isEmpty());
        assertEquals("demo.api.Source", provides.service());
    }

    @Test void independentlyBuiltDirectivesCanBeUsedAsMapKeys() {
        var first = example();
        var second = example();
        var export = first.exports().iterator().next();
        var exported = second.exports().iterator().next();
        assertTrue(export.equals(exported));
        assertEquals(export.hashCode(), exported.hashCode());
        assertEquals(0, export.compareTo(exported));
        var open = first.opens().iterator().next();
        var opened = second.opens().iterator().next();
        assertTrue(open.equals(opened));
        assertEquals(open.hashCode(), opened.hashCode());
        assertEquals(0, open.compareTo(opened));
        var service = first.provides().iterator().next();
        var provided = second.provides().iterator().next();
        assertTrue(service.equals(provided));
        assertEquals(service.hashCode(), provided.hashCode());
        assertEquals(0, service.compareTo(provided));
        assertEquals(0, dependency(first).compareTo(dependency(second)));
        assertEquals("ok", Map.of(service, "ok").get(provided));
    }

    @Test void resolvedSystemModuleCanBeReadUntilReaderCloses() throws Exception {
        var module = ModuleLayer.boot().configuration().findModule("java.logging").orElseThrow();
        assertEquals("java.logging", module.name());
        assertTrue(module.toString().contains(module.name()));
        ModuleReader reader = module.reference().open();
        try (var stream = reader.open("module-info.class").orElseThrow()) {
            var descriptor = ModuleDescriptor.read(stream, () -> fail("system image contains ModulePackages"));
            assertEquals(module.reference().descriptor(), descriptor);
            assertTrue(descriptor.packages().contains("java.util.logging"));
        } finally {
            reader.close();
        }
        assertThrows(IOException.class, () -> reader.find("module-info.class"));
    }

    @Test void sameBitHasDifferentMeaningByLocationAndVersion() {
        var latest = ClassFileFormatVersion.latest();
        assertEquals(latest, ClassFileFormatVersion.valueOf(Runtime.version()));
        assertEquals(latest, ClassFileFormatVersion.fromMajor(latest.major()));
        assertEquals(Runtime.version().feature(), latest.runtimeVersion().feature());
        int shared = AccessFlag.SYNCHRONIZED.mask();
        assertEquals(AccessFlag.TRANSITIVE.mask(), shared);
        assertEquals(Set.of(AccessFlag.SYNCHRONIZED), AccessFlag.maskToAccessFlags(shared, Location.METHOD));
        assertEquals(Set.of(AccessFlag.TRANSITIVE),
                AccessFlag.maskToAccessFlags(shared, Location.MODULE_REQUIRES, latest));
        assertTrue(AccessFlag.PUBLIC.sourceModifier());
        assertFalse(AccessFlag.SYNTHETIC.sourceModifier());
        assertFalse(AccessFlag.MODULE.locations(ClassFileFormatVersion.RELEASE_8).contains(Location.CLASS));
        assertTrue(AccessFlag.MODULE.locations(latest).contains(Location.CLASS));
        for (var location : List.of(Location.METHOD, Location.CLASS, Location.MODULE_REQUIRES)) {
            assertEquals(location.flagsMask(), location.flagsMask(latest));
            assertEquals(location.flags(), location.flags(latest));
            int mask = location.flags(latest).stream().mapToInt(AccessFlag::mask).reduce(0, (a, b) -> a | b);
            assertEquals(mask, location.flagsMask(latest));
        }
        assertThrows(IllegalArgumentException.class, () -> AccessFlag.maskToAccessFlags(0x40000000, Location.CLASS));
    }
}
