/*
 * Copyright (c) 2013, 2024, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */

/**
 * @test
 * @bug 8142968 8158456 8298875
 * @modules java.base/jdk.internal.access
 *          java.base/jdk.internal.module
 * @library /test/lib
 * @build jdk.test.lib.util.ModuleInfoWriter
 * @run testng ModuleDescriptorTest
 * @summary Basic test for java.lang.module.ModuleDescriptor and its builder
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.lang.module.InvalidModuleDescriptorException;
import java.lang.module.ModuleDescriptor;
import java.lang.module.ModuleDescriptor.Builder;
import java.lang.module.ModuleDescriptor.Exports;
import java.lang.module.ModuleDescriptor.Opens;
import java.lang.module.ModuleDescriptor.Requires;
import java.lang.module.ModuleDescriptor.Provides;
import java.lang.module.ModuleDescriptor.Requires.Modifier;
import java.lang.module.ModuleDescriptor.Version;
import java.nio.ByteBuffer;
import java.util.ArrayList;
import java.util.Collections;
import java.util.EnumSet;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Objects;
import java.util.Set;
import java.util.stream.Collectors;

import static java.lang.module.ModuleDescriptor.Requires.Modifier.*;

import jdk.internal.access.JavaLangModuleAccess;
import jdk.internal.access.SharedSecrets;
import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassFileVersion;
import java.lang.classfile.ClassTransform;
import java.lang.classfile.attribute.ModuleAttribute;
import java.lang.constant.PackageDesc;
import java.lang.constant.ModuleDesc;
import jdk.test.lib.util.ModuleInfoWriter;



@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)

public class ModuleDescriptorTest {
    private static final JavaLangModuleAccess JLMA = SharedSecrets.getJavaLangModuleAccess();

    
    public Object[][] invalidNames() {
        return new Object[][]{

            { null,             null },
            { "1",              null },
            { "1foo",           null },
            { ".foo",           null },
            { "foo.",           null },
            { "[foo]",          null },
            { "foo.1",          null },
            { "1foo.bar",       null },
            { "foo.1bar",       null },
            { "foo.[bar]",      null },
            { "foo..bar",       null },
            { "foo.bar.1",      null },
            { "foo.bar.1gus",   null },
            { "foo.bar.[gus]",  null },

            { "class",          null },
            { "interface",      null },
            { "true",           null },
            { "false",          null },
            { "null",           null },

            { "x.class",        null },
            { "x.interface",    null },
            { "x.true",         null },
            { "x.false",        null },
            { "x.null",         null },

            { "class.x",        null },
            { "interface.x",    null },
            { "true.x",         null },
            { "false.x",        null },
            { "null.x",         null },

            { "x.class.x",      null },
            { "x.interface.x",  null },
            { "x.true.x",       null },
            { "x.false.x",      null },
            { "x.null.x",       null },

            { "_",              null },

        };
    }


    // requires

    private Requires requires(Set<Modifier> mods, String mn) {
        return requires(mods, mn, null);
    }

    private Requires requires(Set<Modifier> mods, String mn, Version v) {
        Builder builder = ModuleDescriptor.newModule("m");
        if (v == null) {
            builder.requires(mods, mn);
        } else {
            builder.requires(mods, mn, v);
        }
        Set<Requires> requires = builder.build().requires();
        Assertions.assertTrue(requires.size() == 2);
        Iterator<Requires> iterator = requires.iterator();
        Requires r = iterator.next();
        if (r.name().equals("java.base")) {
            r = iterator.next();
        } else {
            Requires other = iterator.next();
            ValueAssertions.assertValueEquals(other.name(), "java.base");
        }
        return r;
    }

    private Requires requires(String mn) {
        return requires(Collections.emptySet(), mn);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithRequires() {
        Requires r1 = requires("foo");
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("m").requires(r1).build();
        ValueAssertions.assertValueEquals(descriptor.requires().size(), 2);
        var iterator = descriptor.requires().iterator();
        Requires r2 = iterator.next();
        if (r2.name().equals("java.base")) {
            r2 = iterator.next();
        }
        ValueAssertions.assertValueEquals(r1, r2);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithNoModifiers() {
        Requires r = requires(EnumSet.noneOf(Requires.Modifier.class), "foo");
        ValueAssertions.assertValueEquals(r, r);
        Assertions.assertTrue(r.compareTo(r) == 0);
        Assertions.assertTrue(r.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(r.name(), "foo");
        Assertions.assertFalse(r.compiledVersion().isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithOneModifier() {
        Requires r = requires(EnumSet.of(TRANSITIVE), "foo");
        ValueAssertions.assertValueEquals(r, r);
        Assertions.assertTrue(r.compareTo(r) == 0);
        ValueAssertions.assertValueEquals(r.modifiers(), EnumSet.of(TRANSITIVE));
        ValueAssertions.assertValueEquals(r.name(), "foo");
        Assertions.assertFalse(r.compiledVersion().isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithTwoModifiers() {
        Requires r = requires(EnumSet.of(TRANSITIVE, SYNTHETIC), "foo");
        ValueAssertions.assertValueEquals(r, r);
        Assertions.assertTrue(r.compareTo(r) == 0);
        ValueAssertions.assertValueEquals(r.modifiers(), EnumSet.of(TRANSITIVE, SYNTHETIC));
        ValueAssertions.assertValueEquals(r.name(), "foo");
        Assertions.assertFalse(r.compiledVersion().isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithAllModifiers() {
        Requires r = requires(EnumSet.allOf(Modifier.class), "foo");
        ValueAssertions.assertValueEquals(r, r);
        Assertions.assertTrue(r.compareTo(r) == 0);
        ValueAssertions.assertValueEquals(r.modifiers(), EnumSet.of(TRANSITIVE, STATIC, SYNTHETIC, MANDATED));
        ValueAssertions.assertValueEquals(r.name(), "foo");
        Assertions.assertFalse(r.compiledVersion().isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithCompiledVersion() {
        Version v = Version.parse("1.0");
        Requires r = requires(Set.of(), "foo", v);
        ValueAssertions.assertValueEquals(r, r);
        Assertions.assertTrue(r.compareTo(r) == 0);
        ValueAssertions.assertValueEquals(r.modifiers(), Set.of());
        ValueAssertions.assertValueEquals(r.name(), "foo");
        Assertions.assertTrue(r.compiledVersion().isPresent());
        ValueAssertions.assertValueEquals(r.compiledVersion().get().toString(), "1.0");
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithDuplicatesRequires() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            Requires r = requires("foo");
            ModuleDescriptor.newModule("m").requires(r).requires(r);
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresSelfWithRequires() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Requires r = requires("foo");
            ModuleDescriptor.newModule("foo").requires(r);
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresSelfWithNoModifier() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("m").requires("m");
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresSelfWithOneModifier() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("m").requires(Set.of(TRANSITIVE), "m");
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresSelfWithAllModifiers() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("m").requires(EnumSet.allOf(Modifier.class), "m");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testRequiresWithBadModuleName(String mn, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            requires(EnumSet.noneOf(Modifier.class), mn);
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithNullRequires() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("m").requires((Requires) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithNullModifiers() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("m").requires(null, "foo");
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresWithNullVersion() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("m").requires(Set.of(), "foo", null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testRequiresCompare() {
        Requires r1 = requires(EnumSet.noneOf(Modifier.class), "foo");
        Requires r2 = requires(EnumSet.noneOf(Modifier.class), "bar");
        int n = "foo".compareTo("bar");
        Assertions.assertTrue(r1.compareTo(r2) == n);
        Assertions.assertTrue(r2.compareTo(r1) == -n);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresCompareWithDifferentModifiers() {
        Requires r1 = requires(EnumSet.of(TRANSITIVE), "foo");
        Requires r2 = requires(EnumSet.of(SYNTHETIC), "foo");
        int n = Integer.compare(1 << TRANSITIVE.ordinal(), 1 << SYNTHETIC.ordinal());
        Assertions.assertTrue(r1.compareTo(r2) == n);
        Assertions.assertTrue(r2.compareTo(r1) == -n);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresCompareWithSameModifiers() {
        Requires r1 = requires(EnumSet.of(SYNTHETIC), "foo");
        Requires r2 = requires(EnumSet.of(SYNTHETIC), "foo");
        Assertions.assertTrue(r1.compareTo(r2) == 0);
        Assertions.assertTrue(r2.compareTo(r1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresCompareWithSameCompiledVersion() {
        Requires r1 = requires(Set.of(), "foo", Version.parse("2.0"));
        Requires r2 = requires(Set.of(), "foo", Version.parse("2.0"));
        Assertions.assertTrue(r1.compareTo(r2) == 0);
        Assertions.assertTrue(r2.compareTo(r1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresCompareWithDifferentCompiledVersion() {
        Requires r1 = requires(Set.of(), "foo", Version.parse("1.0"));
        Requires r2 = requires(Set.of(), "foo", Version.parse("2.0"));
        Assertions.assertTrue(r1.compareTo(r2) < 0);
        Assertions.assertTrue(r2.compareTo(r1) > 0);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresEqualsAndHashCode() {
        Requires r1 = requires("foo");
        Requires r2 = requires("foo");
        ValueAssertions.assertValueEquals(r1, r2);
        Assertions.assertTrue(r1.hashCode() == r2.hashCode());

        r1 = requires(EnumSet.allOf(Requires.Modifier.class), "foo");
        r2 = requires(EnumSet.allOf(Requires.Modifier.class), "foo");
        ValueAssertions.assertValueEquals(r1, r2);
        Assertions.assertTrue(r1.hashCode() == r2.hashCode());

        r1 = requires("foo");
        r2 = requires("bar");
        ValueAssertions.assertValueNotEquals(r1, r2);

        r1 = requires(EnumSet.allOf(Requires.Modifier.class), "foo");
        r2 = requires(Set.of(), "foo");
        ValueAssertions.assertValueNotEquals(r1, r2);

        Version v1 = Version.parse("1.0");
        r1 = requires(EnumSet.allOf(Requires.Modifier.class), "foo", v1);
        r2 = requires(EnumSet.allOf(Requires.Modifier.class), "foo", v1);
        ValueAssertions.assertValueEquals(r1, r2);
        Assertions.assertTrue(r1.hashCode() == r2.hashCode());

        Version v2 = Version.parse("2.0");
        r1 = requires(EnumSet.allOf(Requires.Modifier.class), "foo", v1);
        r2 = requires(EnumSet.allOf(Requires.Modifier.class), "foo", v2);
        ValueAssertions.assertValueNotEquals(r1, r2);
    }

    @org.junit.jupiter.api.Test
    public void testRequiresToString() {
        Requires r = requires(EnumSet.noneOf(Modifier.class), "foo");
        Assertions.assertTrue(r.toString().contains("foo"));
    }


    // exports

    private Exports exports(Set<Exports.Modifier> mods, String pn) {
        return ModuleDescriptor.newModule("foo")
            .exports(mods, pn)
            .build()
            .exports()
            .iterator()
            .next();
    }

    private Exports exports(String pn) {
        return exports(Set.of(), pn);
    }

    private Exports exports(Set<Exports.Modifier> mods, String pn, String target) {
        return ModuleDescriptor.newModule("foo")
            .exports(mods, pn, Set.of(target))
            .build()
            .exports()
            .iterator()
            .next();
    }

    private Exports exports(String pn, String target) {
        return exports(Set.of(), pn, target);
    }


    @org.junit.jupiter.api.Test
    public void testExportsExports() {
        Exports e1 = exports("p");
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("m").exports(e1).build();
        Exports e2 = descriptor.exports().iterator().next();
        ValueAssertions.assertValueEquals(e1, e2);
    }

    @org.junit.jupiter.api.Test
    public void testExportsToAll() {
        Exports e = exports("p");
        ValueAssertions.assertValueEquals(e, e);
        Assertions.assertTrue(e.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(e.source(), "p");
        Assertions.assertFalse(e.isQualified());
        Assertions.assertTrue(e.targets().isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testExportsToTarget() {
        Exports e = exports("p", "bar");
        ValueAssertions.assertValueEquals(e, e);
        Assertions.assertTrue(e.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(e.source(), "p");
        Assertions.assertTrue(e.isQualified());
        Assertions.assertTrue(e.targets().size() == 1);
        Assertions.assertTrue(e.targets().contains("bar"));
    }

    @org.junit.jupiter.api.Test
    public void testExportsToTargets() {
        Set<String> targets = new HashSet<>();
        targets.add("bar");
        targets.add("gus");
        Exports e
            = ModuleDescriptor.newModule("foo")
                .exports("p", targets)
                .build()
                .exports()
                .iterator()
                .next();
        ValueAssertions.assertValueEquals(e, e);
        Assertions.assertTrue(e.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(e.source(), "p");
        Assertions.assertTrue(e.isQualified());
        Assertions.assertTrue(e.targets().size() == 2);
        Assertions.assertTrue(e.targets().contains("bar"));
        Assertions.assertTrue(e.targets().contains("gus"));
    }

    @org.junit.jupiter.api.Test
    public void testExportsToAllWithModifier() {
        Exports e = exports(Set.of(Exports.Modifier.SYNTHETIC), "p");
        ValueAssertions.assertValueEquals(e, e);
        Assertions.assertTrue(e.modifiers().size() == 1);
        Assertions.assertTrue(e.modifiers().contains(Exports.Modifier.SYNTHETIC));
        ValueAssertions.assertValueEquals(e.source(), "p");
        Assertions.assertFalse(e.isQualified());
        Assertions.assertTrue(e.targets().isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testExportsToTargetWithModifier() {
        Exports e = exports(Set.of(Exports.Modifier.SYNTHETIC), "p", "bar");
        ValueAssertions.assertValueEquals(e, e);
        Assertions.assertTrue(e.modifiers().size() == 1);
        Assertions.assertTrue(e.modifiers().contains(Exports.Modifier.SYNTHETIC));
        ValueAssertions.assertValueEquals(e.source(), "p");
        Assertions.assertTrue(e.isQualified());
        Assertions.assertTrue(e.targets().size() == 1);
        Assertions.assertTrue(e.targets().contains("bar"));
    }

    @org.junit.jupiter.api.Test
    public void testExportsWithDuplicate1() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            Exports e = exports("p");
            ModuleDescriptor.newModule("foo").exports(e).exports(e);
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsWithDuplicate2() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newModule("foo").exports("p").exports("p");
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsWithEmptySet() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").exports("p", Collections.emptySet());
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testExportsWithBadName(String pn, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").exports(pn);
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsWithNullExports() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").exports((Exports) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsWithNullTargets() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").exports("p", (Set<String>) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsCompare() {
        Exports e1 = exports("p");
        Exports e2 = exports("p");
        ValueAssertions.assertValueEquals(e1, e2);
        Assertions.assertTrue(e1.hashCode() == e2.hashCode());
        Assertions.assertTrue(e1.compareTo(e2) == 0);
        Assertions.assertTrue(e2.compareTo(e1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testExportsCompareWithSameModifiers() {
        Exports e1 = exports(Set.of(Exports.Modifier.SYNTHETIC), "p");
        Exports e2 = exports(Set.of(Exports.Modifier.SYNTHETIC), "p");
        ValueAssertions.assertValueEquals(e1, e2);
        Assertions.assertTrue(e1.hashCode() == e2.hashCode());
        Assertions.assertTrue(e1.compareTo(e2) == 0);
        Assertions.assertTrue(e2.compareTo(e1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testExportsCompareWithDifferentModifiers() {
        Exports e1 = exports(Set.of(Exports.Modifier.SYNTHETIC), "p");
        Exports e2 = exports("p");
        ValueAssertions.assertValueNotEquals(e1, e2);
        Assertions.assertTrue(e1.compareTo(e2) == 1);
        Assertions.assertTrue(e2.compareTo(e1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testExportsCompareWithSameTargets() {
        Exports e1 = exports("p", "x");
        Exports e2 = exports("p", "x");
        ValueAssertions.assertValueEquals(e1, e2);
        Assertions.assertTrue(e1.hashCode() == e2.hashCode());
        Assertions.assertTrue(e1.compareTo(e2) == 0);
        Assertions.assertTrue(e2.compareTo(e1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testExportsCompareWithDifferentTargets() {
        Exports e1 = exports("p", "y");
        Exports e2 = exports("p", "x");
        ValueAssertions.assertValueNotEquals(e1, e2);
        Assertions.assertTrue(e1.compareTo(e2) == 1);
        Assertions.assertTrue(e2.compareTo(e1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testExportsToString() {
        String s = ModuleDescriptor.newModule("foo")
            .exports("p1", Set.of("bar"))
            .build()
            .exports()
            .iterator()
            .next()
            .toString();
        Assertions.assertTrue(s.contains("p1"));
        Assertions.assertTrue(s.contains("bar"));
    }


    // opens

    private Opens opens(Set<Opens.Modifier> mods, String pn) {
        return ModuleDescriptor.newModule("foo")
                .opens(mods, pn)
                .build()
                .opens()
                .iterator()
                .next();
    }

    private Opens opens(String pn) {
        return opens(Set.of(), pn);
    }

    private Opens opens(Set<Opens.Modifier> mods, String pn, String target) {
        return ModuleDescriptor.newModule("foo")
                .opens(mods, pn, Set.of(target))
                .build()
                .opens()
                .iterator()
                .next();
    }

    private Opens opens(String pn, String target) {
        return opens(Set.of(), pn, target);
    }

    @org.junit.jupiter.api.Test
    public void testOpensOpens() {
        Opens o1 = opens("p");
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("m").opens(o1).build();
        Opens o2 = descriptor.opens().iterator().next();
        ValueAssertions.assertValueEquals(o1, o2);
    }

    @org.junit.jupiter.api.Test
    public void testOpensToAll() {
        Opens o = opens("p");
        ValueAssertions.assertValueEquals(o, o);
        Assertions.assertTrue(o.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(o.source(), "p");
        Assertions.assertFalse(o.isQualified());
        Assertions.assertTrue(o.targets().isEmpty());
    }


    @org.junit.jupiter.api.Test
    public void testOpensToTarget() {
        Opens o = opens("p", "bar");
        ValueAssertions.assertValueEquals(o, o);
        Assertions.assertTrue(o.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(o.source(), "p");
        Assertions.assertTrue(o.isQualified());
        Assertions.assertTrue(o.targets().size() == 1);
        Assertions.assertTrue(o.targets().contains("bar"));
    }

    @org.junit.jupiter.api.Test
    public void testOpensToTargets() {
        Set<String> targets = new HashSet<>();
        targets.add("bar");
        targets.add("gus");
        Opens o = ModuleDescriptor.newModule("foo")
                .opens("p", targets)
                .build()
                .opens()
                .iterator()
                .next();
        ValueAssertions.assertValueEquals(o, o);
        Assertions.assertTrue(o.modifiers().isEmpty());
        ValueAssertions.assertValueEquals(o.source(), "p");
        Assertions.assertTrue(o.isQualified());
        Assertions.assertTrue(o.targets().size() == 2);
        Assertions.assertTrue(o.targets().contains("bar"));
        Assertions.assertTrue(o.targets().contains("gus"));
    }

    @org.junit.jupiter.api.Test
    public void testOpensWithDuplicate1() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            Opens o = opens("p");
            ModuleDescriptor.newModule("foo").opens(o).opens(o);
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensWithDuplicate2() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newModule("foo").opens("p").opens("p");
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensWithEmptySet() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").opens("p", Collections.emptySet());
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testOpensWithBadName(String pn, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").opens(pn);
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensWithNullExports() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").opens((Opens) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensWithNullTargets() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").opens("p", (Set<String>) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensCompare() {
        Opens o1 = opens("p");
        Opens o2 = opens("p");
        ValueAssertions.assertValueEquals(o1, o2);
        Assertions.assertTrue(o1.hashCode() == o2.hashCode());
        Assertions.assertTrue(o1.compareTo(o2) == 0);
        Assertions.assertTrue(o2.compareTo(o1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testOpensCompareWithSameModifiers() {
        Opens o1 = opens(Set.of(Opens.Modifier.SYNTHETIC), "p");
        Opens o2 = opens(Set.of(Opens.Modifier.SYNTHETIC), "p");
        ValueAssertions.assertValueEquals(o1, o2);
        Assertions.assertTrue(o1.hashCode() == o2.hashCode());
        Assertions.assertTrue(o1.compareTo(o2) == 0);
        Assertions.assertTrue(o2.compareTo(o1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testOpensCompareWithDifferentModifiers() {
        Opens o1 = opens(Set.of(Opens.Modifier.SYNTHETIC), "p");
        Opens o2 = opens("p");
        ValueAssertions.assertValueNotEquals(o1, o2);
        Assertions.assertTrue(o1.compareTo(o2) == 1);
        Assertions.assertTrue(o2.compareTo(o1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testOpensCompareWithSameTargets() {
        Opens o1 = opens("p", "x");
        Opens o2 = opens("p", "x");
        ValueAssertions.assertValueEquals(o1, o2);
        Assertions.assertTrue(o1.hashCode() == o2.hashCode());
        Assertions.assertTrue(o1.compareTo(o2) == 0);
        Assertions.assertTrue(o2.compareTo(o1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testOpensCompareWithDifferentTargets() {
        Opens o1 = opens("p", "y");
        Opens o2 = opens("p", "x");
        ValueAssertions.assertValueNotEquals(o1, o2);
        Assertions.assertTrue(o1.compareTo(o2) == 1);
        Assertions.assertTrue(o2.compareTo(o1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testOpensToString() {
        String s = ModuleDescriptor.newModule("foo")
                .opens("p1", Set.of("bar"))
                .build()
                .opens()
                .iterator()
                .next()
                .toString();
        Assertions.assertTrue(s.contains("p1"));
        Assertions.assertTrue(s.contains("bar"));
    }


    // uses

    @org.junit.jupiter.api.Test
    public void testUses() {
        Set<String> uses
            = ModuleDescriptor.newModule("foo")
                .uses("p.S")
                .uses("q.S")
                .build()
                .uses();
        Assertions.assertTrue(uses.size() == 2);
        Assertions.assertTrue(uses.contains("p.S"));
        Assertions.assertTrue(uses.contains("q.S"));
    }

    @org.junit.jupiter.api.Test
    public void testUsesWithDuplicate() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newModule("foo").uses("p.S").uses("p.S");
        });
    }

    @org.junit.jupiter.api.Test
    public void testUsesWithSimpleIdentifier() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").uses("S");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testUsesWithBadName(String service, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").uses(service);
        });
    }


    // provides

    private Provides provides(String st, String pc) {
        return ModuleDescriptor.newModule("foo")
            .provides(st, List.of(pc))
            .build()
            .provides()
            .iterator()
            .next();
    }

    private Provides provides(String st, List<String> pns) {
        return ModuleDescriptor.newModule("foo")
                .provides(st, pns)
                .build()
                .provides()
                .iterator()
                .next();
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithProvides() {
        Provides p1 = provides("p.S", "q.S1");
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("m")
                .provides(p1)
                .build();
        Provides p2 = descriptor.provides().iterator().next();
        ValueAssertions.assertValueEquals(p1, p2);
    }


    @org.junit.jupiter.api.Test
    public void testProvides() {
        Set<Provides> set = ModuleDescriptor.newModule("foo")
                .provides("p.S", List.of("q.P1", "q.P2"))
                .build()
                .provides();
        Assertions.assertTrue(set.size() == 1);

        Provides p = set.iterator().next();
        ValueAssertions.assertValueEquals(p, p);
        ValueAssertions.assertValueEquals(p.service(), "p.S");
        Assertions.assertTrue(p.providers().size() == 2);
        ValueAssertions.assertValueEquals(p.providers().get(0), "q.P1");
        ValueAssertions.assertValueEquals(p.providers().get(1), "q.P2");
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithDuplicateProvides() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            Provides p = provides("p.S", "q.S2");
            ModuleDescriptor.newModule("m").provides("p.S", List.of("q.S1")).provides(p);
        });
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithEmptySet() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").provides("p.Service", Collections.emptyList());
        });
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithSimpleIdentifier1() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").provides("S", List.of("q.P"));
        });
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithSimpleIdentifier2() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").provides("p.S", List.of("P"));
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testProvidesWithBadService(String service, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").provides(service, List.of("p.Provider"));
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testProvidesWithBadProvider(String provider, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            List<String> names = new ArrayList<>(); // allows nulls
            names.add(provider);
            ModuleDescriptor.newModule("foo").provides("p.Service", names);
        });
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithNullProvides() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").provides((Provides) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testProvidesWithNullProviders() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").provides("p.S", (List<String>) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testProvidesCompare() {
        Provides p1 = provides("p.S", "q.S1");
        Provides p2 = provides("p.S", "q.S1");
        ValueAssertions.assertValueEquals(p1, p2);
        Assertions.assertTrue(p1.hashCode() == p2.hashCode());
        Assertions.assertTrue(p1.compareTo(p2) == 0);
        Assertions.assertTrue(p2.compareTo(p1) == 0);
    }

    @org.junit.jupiter.api.Test
    public void testProvidesCompareWithDifferentService() {
        Provides p1 = provides("p.S2", "q.S1");
        Provides p2 = provides("p.S1", "q.S1");
        ValueAssertions.assertValueNotEquals(p1, p2);
        Assertions.assertTrue(p1.compareTo(p2) == 1);
        Assertions.assertTrue(p2.compareTo(p1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testProvidesCompareWithDifferentProviders1() {
        Provides p1 = provides("p.S", "q.S2");
        Provides p2 = provides("p.S", "q.S1");
        ValueAssertions.assertValueNotEquals(p1, p2);
        Assertions.assertTrue(p1.compareTo(p2) == 1);
        Assertions.assertTrue(p2.compareTo(p1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testProvidesCompareWithDifferentProviders2() {
        Provides p1 = provides("p.S", List.of("q.S1", "q.S2"));
        Provides p2 = provides("p.S", "q.S1");
        ValueAssertions.assertValueNotEquals(p1, p2);
        Assertions.assertTrue(p1.compareTo(p2) == 1);
        Assertions.assertTrue(p2.compareTo(p1) == -1);
    }

    // packages

    @org.junit.jupiter.api.Test
    public void testPackages1() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p", "q"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 2);
        Assertions.assertTrue(packages.contains("p"));
        Assertions.assertTrue(packages.contains("q"));
    }

    @org.junit.jupiter.api.Test
    public void testPackages2() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p"))
                .packages(Set.of("q"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 2);
        Assertions.assertTrue(packages.contains("p"));
        Assertions.assertTrue(packages.contains("q"));
    }


    @org.junit.jupiter.api.Test
    public void testPackagesWithEmptySet() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Collections.emptySet())
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 0);
    }

    @org.junit.jupiter.api.Test
    public void testPackagesDuplicate() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p"))
                .packages(Set.of("p"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndExportsPackage1() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p"))
                .exports("p")
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndExportsPackage2() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .exports("p")
                .packages(Set.of("p"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndOpensPackage1() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p"))
                .opens("p")
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndOpensPackage2() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .opens("p")
                .packages(Set.of("p"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndProvides1() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p"))
                .provides("q.S", List.of("p.T"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndProvides2() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .provides("q.S", List.of("p.T"))
                .packages(Set.of("p"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndMainClass1() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .packages(Set.of("p"))
                .mainClass("p.Main")
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndMainClass2() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .mainClass("p.Main")
                .packages(Set.of("p"))
                .build()
                .packages();
        Assertions.assertTrue(packages.size() == 1);
        Assertions.assertTrue(packages.contains("p"));
    }

    @org.junit.jupiter.api.Test
    public void testPackagesAndAll() {
        Set<String> packages = ModuleDescriptor.newModule("foo")
                .exports("p1")
                .opens("p2")
                .packages(Set.of("p3"))
                .provides("q.S", List.of("p4.T"))
                .mainClass("p5.Main")
                .build()
                .packages();
        Assertions.assertTrue(Objects.equals(packages, Set.of("p1", "p2", "p3", "p4", "p5")));
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testPackagesWithBadName(String pn, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<String> pkgs = new HashSet<>();  // allows nulls
            pkgs.add(pn);
            ModuleDescriptor.newModule("foo").packages(pkgs);
        });
    }

    // name

    @org.junit.jupiter.api.Test
    public void testModuleName() {
        String mn = ModuleDescriptor.newModule("foo").build().name();
        ValueAssertions.assertValueEquals(mn, "foo");
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testBadModuleName(String mn, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule(mn);
        });
    }


    // version

    @org.junit.jupiter.api.Test
    public void testVersion1() {
        Version v1 = Version.parse("1.0");
        Version v2 = ModuleDescriptor.newModule("foo")
                .version(v1)
                .build()
                .version()
                .get();
        ValueAssertions.assertValueEquals(v1, v2);
    }

    @org.junit.jupiter.api.Test
    public void testVersion2() {
        String vs = "1.0";
        Version v1 = ModuleDescriptor.newModule("foo")
                .version(vs)
                .build()
                .version()
                .get();
        Version v2 = Version.parse(vs);
        ValueAssertions.assertValueEquals(v1, v2);
    }

    @org.junit.jupiter.api.Test
    public void testNullVersion1() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            ModuleDescriptor.newModule("foo").version((Version) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullVersion2() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").version((String) null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testEmptyVersion() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").version("");
        });
    }


    
    public Object[][] unparseableVersions() {
        return new Object[][]{

                { null,  "A1" },    // no version < unparseable
                { "A1",  "A2" },    // unparseable < unparseable
                { "A1",  "1.0" },   // unparseable < parseable

        };
    }

    /**
     * Basic test for unparseable module versions
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("unparseableVersions")
    public void testUnparseableModuleVersion(String vs1, String vs2) {
        ModuleDescriptor descriptor1 = newModule("m", vs1);
        ModuleDescriptor descriptor2 = newModule("m", vs2);

        if (vs1 != null && !isParsableVersion(vs1)) {
            Assertions.assertFalse(descriptor1.version().isPresent());
            Assertions.assertTrue(descriptor1.rawVersion().isPresent());
            ValueAssertions.assertValueEquals(descriptor1.rawVersion().get(), vs1);
        }

        if (vs2 != null && !isParsableVersion(vs2)) {
            Assertions.assertFalse(descriptor2.version().isPresent());
            Assertions.assertTrue(descriptor2.rawVersion().isPresent());
            ValueAssertions.assertValueEquals(descriptor2.rawVersion().get(), vs2);
        }

        Assertions.assertFalse(descriptor1.equals(descriptor2));
        Assertions.assertFalse(descriptor2.equals(descriptor1));
        Assertions.assertTrue(descriptor1.compareTo(descriptor2) == -1);
        Assertions.assertTrue(descriptor2.compareTo(descriptor1) == 1);
    }

    /**
     * Basic test for requiring a module with an unparseable version recorded
     * at compile version.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("unparseableVersions")
    public void testUnparseableCompiledVersion(String vs1, String vs2) {
        Requires r1 = newRequires("m", vs1);
        Requires r2 = newRequires("m", vs2);

        if (vs1 != null && !isParsableVersion(vs1)) {
            Assertions.assertFalse(r1.compiledVersion().isPresent());
            Assertions.assertTrue(r1.rawCompiledVersion().isPresent());
            ValueAssertions.assertValueEquals(r1.rawCompiledVersion().get(), vs1);
        }

        if (vs2 != null && !isParsableVersion(vs2)) {
            Assertions.assertFalse(r2.compiledVersion().isPresent());
            Assertions.assertTrue(r2.rawCompiledVersion().isPresent());
            ValueAssertions.assertValueEquals(r2.rawCompiledVersion().get(), vs2);
        }

        Assertions.assertFalse(r1.equals(r2));
        Assertions.assertFalse(r2.equals(r1));
        Assertions.assertTrue(r1.compareTo(r2) == -1);
        Assertions.assertTrue(r2.compareTo(r1) == 1);
    }

    private ModuleDescriptor newModule(String name, String vs) {
        Builder builder = JLMA.newModuleBuilder(name, false, Set.of());
        if (vs != null)
            builder.version(vs);
        builder.requires("java.base");
        ByteBuffer bb = ModuleInfoWriter.toByteBuffer(builder.build());
        return ModuleDescriptor.read(bb);
    }

    private Requires newRequires(String name, String vs) {
        Builder builder = JLMA.newModuleBuilder("foo", false, Set.of());
        if (vs == null) {
            builder.requires(name);
        } else {
            JLMA.requires(builder, Set.of(), name, vs);
        }
        Set<ModuleDescriptor.Requires> requires = builder.build().requires();
        Iterator<ModuleDescriptor.Requires> iterator = requires.iterator();
        ModuleDescriptor.Requires r = iterator.next();
        if (r.name().equals("java.base")) {
            r = iterator.next();
        }
        return r;
    }

    private boolean isParsableVersion(String vs) {
        try {
            Version.parse(vs);
            return true;
        } catch (IllegalArgumentException e) {
            return false;
        }
    }


    // toNameAndVersion

    @org.junit.jupiter.api.Test
    public void testToNameAndVersion() {
        ModuleDescriptor md1 = ModuleDescriptor.newModule("foo").build();
        ValueAssertions.assertValueEquals(md1.toNameAndVersion(), "foo");

        ModuleDescriptor md2 = ModuleDescriptor.newModule("foo").version("1.0").build();
        ValueAssertions.assertValueEquals(md2.toNameAndVersion(), "foo@1.0");
    }


    // open modules

    @org.junit.jupiter.api.Test
    public void testOpenModule() {
        ModuleDescriptor descriptor = ModuleDescriptor.newOpenModule("foo")
                .requires("bar")
                .exports("p")
                .provides("p.Service", List.of("q.ServiceImpl"))
                .build();

        // modifiers
        Assertions.assertTrue(descriptor.modifiers().contains(ModuleDescriptor.Modifier.OPEN));
        Assertions.assertTrue(descriptor.isOpen());

        // requires
        Assertions.assertTrue(descriptor.requires().size() == 2);
        Set<String> names = descriptor.requires()
                .stream()
                .map(Requires::name)
                .collect(Collectors.toSet());
        ValueAssertions.assertValueEquals(names, Set.of("bar", "java.base"));

        // packages
        ValueAssertions.assertValueEquals(descriptor.packages(), Set.of("p", "q"));

        // exports
        Assertions.assertTrue(descriptor.exports().size() == 1);
        names = descriptor.exports()
                .stream()
                .map(Exports::source)
                .collect(Collectors.toSet());
        ValueAssertions.assertValueEquals(names, Set.of("p"));

        // opens
        Assertions.assertTrue(descriptor.opens().isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testOpensOnOpenModule1() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newOpenModule("foo").opens("p");
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensOnOpenModule2() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newOpenModule("foo").opens("p", Set.of("bar"));
        });
    }

    @org.junit.jupiter.api.Test
    public void testIsOpen() {
        Assertions.assertFalse(ModuleDescriptor.newModule("m").build().isOpen());
        Assertions.assertFalse(ModuleDescriptor.newAutomaticModule("m").build().isOpen());
        Assertions.assertTrue(ModuleDescriptor.newOpenModule("m").build().isOpen());
    }


    // automatic modules

    @org.junit.jupiter.api.Test
    public void testAutomaticModule() {
        ModuleDescriptor descriptor = ModuleDescriptor.newAutomaticModule("foo")
                .packages(Set.of("p"))
                .provides("p.Service", List.of("q.ServiceImpl"))
                .build();

        // modifiers
        Assertions.assertTrue(descriptor.modifiers().contains(ModuleDescriptor.Modifier.AUTOMATIC));
        Assertions.assertTrue(descriptor.isAutomatic());

        // requires
        Assertions.assertTrue(descriptor.requires().size() == 1);
        Set<String> names = descriptor.requires()
                .stream()
                .map(Requires::name)
                .collect(Collectors.toSet());
        ValueAssertions.assertValueEquals(names, Set.of("java.base"));

        // packages
        ValueAssertions.assertValueEquals(descriptor.packages(), Set.of("p", "q"));
        Assertions.assertTrue(descriptor.exports().isEmpty());
        Assertions.assertTrue(descriptor.opens().isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testRequiresOnAutomaticModule() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newAutomaticModule("foo").requires("java.base");
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsOnAutomaticModule1() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newAutomaticModule("foo").exports("p");
        });
    }

    @org.junit.jupiter.api.Test
    public void testExportsOnAutomaticModule2() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newAutomaticModule("foo").exports("p", Set.of("bar"));
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensOnAutomaticModule1() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newAutomaticModule("foo").opens("p");
        });
    }

    @org.junit.jupiter.api.Test
    public void testOpensOnAutomaticModule2() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newAutomaticModule("foo").opens("p", Set.of("bar"));
        });
    }

    @org.junit.jupiter.api.Test
    public void testUsesOnAutomaticModule() {
        Assertions.assertThrows(IllegalStateException.class, () -> {
            ModuleDescriptor.newAutomaticModule("foo").uses("p.Service");
        });
    }

    @org.junit.jupiter.api.Test
    public void testIsAutomatic() {
        ModuleDescriptor descriptor1 = ModuleDescriptor.newModule("foo").build();
        Assertions.assertFalse(descriptor1.isAutomatic());

        ModuleDescriptor descriptor2 = ModuleDescriptor.newOpenModule("foo").build();
        Assertions.assertFalse(descriptor2.isAutomatic());

        ModuleDescriptor descriptor3 = ModuleDescriptor.newAutomaticModule("foo").build();
        Assertions.assertTrue(descriptor3.isAutomatic());
    }


    // newModule with modifiers

    @org.junit.jupiter.api.Test
    public void testNewModuleToBuildAutomaticModule() {
        Set<ModuleDescriptor.Modifier> ms = Set.of(ModuleDescriptor.Modifier.AUTOMATIC);
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("foo", ms).build();
        Assertions.assertTrue(descriptor.modifiers().equals(ms));
        Assertions.assertTrue(descriptor.isAutomatic());
    }

    @org.junit.jupiter.api.Test
    public void testNewModuleToBuildOpenModule() {
        Set<ModuleDescriptor.Modifier> ms = Set.of(ModuleDescriptor.Modifier.OPEN);
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("foo", ms).build();
        Assertions.assertTrue(descriptor.modifiers().equals(ms));
        Assertions.assertTrue(descriptor.isOpen());

        ms = Set.of(ModuleDescriptor.Modifier.OPEN, ModuleDescriptor.Modifier.SYNTHETIC);
        descriptor = ModuleDescriptor.newModule("foo", ms).build();
        Assertions.assertTrue(descriptor.modifiers().equals(ms));
        Assertions.assertTrue(descriptor.isOpen());
    }

    @org.junit.jupiter.api.Test
    public void testNewModuleToBuildAutomaticAndOpenModule() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Set<ModuleDescriptor.Modifier> ms = Set.of(ModuleDescriptor.Modifier.AUTOMATIC,
                                                       ModuleDescriptor.Modifier.OPEN);
            ModuleDescriptor.newModule("foo", ms);
        });
    }


    // mainClass

    @org.junit.jupiter.api.Test
    public void testMainClass() {
        String mainClass
            = ModuleDescriptor.newModule("foo").mainClass("p.Main").build().mainClass().get();
        ValueAssertions.assertValueEquals(mainClass, "p.Main");
    }

    @org.junit.jupiter.api.Test
    public void testMainClassWithSimpleIdentifier() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            ModuleDescriptor.newModule("foo").mainClass("Main");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNames")
    public void testMainClassWithBadName(String mainClass, String ignore) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Builder builder = ModuleDescriptor.newModule("foo");
            builder.mainClass(mainClass);
        });
    }


    // reads

    private static InputStream EMPTY_INPUT_STREAM = new InputStream() {
        @Override
        public int read() {
            return -1;
        }
    };

    private static InputStream FAILING_INPUT_STREAM = new InputStream() {
        @Override
        public int read() throws IOException {
            throw new IOException();
        }
    };

    /**
     * Basic test reading module-info.class
     */
    @org.junit.jupiter.api.Test
    public void testRead() throws Exception {
        Module base = Object.class.getModule();

        try (InputStream in = base.getResourceAsStream("module-info.class")) {
            ModuleDescriptor descriptor = ModuleDescriptor.read(in);
            Assertions.assertTrue(in.read() == -1); // all bytes read
            ValueAssertions.assertValueEquals(descriptor.name(), "java.base");
        }

        try (InputStream in = base.getResourceAsStream("module-info.class")) {
            ByteBuffer bb = ByteBuffer.wrap(in.readAllBytes());
            ModuleDescriptor descriptor = ModuleDescriptor.read(bb);
            Assertions.assertFalse(bb.hasRemaining()); // no more remaining bytes
            ValueAssertions.assertValueEquals(descriptor.name(), "java.base");
        }
    }

    /**
     * Test ModuleDescriptor with a packager finder
     */
    @org.junit.jupiter.api.Test
    public void testReadsWithPackageFinder() throws Exception {
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("foo")
                .requires("java.base")
                .build();

        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        ModuleInfoWriter.write(descriptor, baos);
        ByteBuffer bb = ByteBuffer.wrap(baos.toByteArray());

        descriptor = ModuleDescriptor.read(bb, () -> Set.of("p", "q"));

        Assertions.assertTrue(descriptor.packages().size() == 2);
        Assertions.assertTrue(descriptor.packages().contains("p"));
        Assertions.assertTrue(descriptor.packages().contains("q"));
    }

    /**
     * Test ModuleDescriptor with a packager finder that doesn't return the
     * complete set of packages.
     */
    @org.junit.jupiter.api.Test
    public void testReadsWithBadPackageFinder() throws Exception {
        ByteBuffer bb = ByteBuffer.wrap(ClassFile.of().buildModule(
                ModuleAttribute.of(
                        ModuleDesc.of("foo"),
                        mb -> mb.requires(ModuleDesc.of("java.base"), 0, null)
                                .exports(PackageDesc.of("p"), 0))));

        // package finder returns a set that doesn't include p
        Assertions.assertThrows(InvalidModuleDescriptorException.class,
                     () -> ModuleDescriptor.read(bb, () -> Set.of("q")));
    }

    @org.junit.jupiter.api.Test
    public void testReadFromEmptyInputStream() throws Exception {
        Assertions.assertThrows(InvalidModuleDescriptorException.class, () -> {
            ModuleDescriptor.read(EMPTY_INPUT_STREAM);
        });
    }

    @org.junit.jupiter.api.Test
    public void testReadFromFailingInputStream() throws Exception {
        Assertions.assertThrows(IOException.class, () -> {
            ModuleDescriptor.read(FAILING_INPUT_STREAM);
        });
    }

    @org.junit.jupiter.api.Test
    public void testReadFromEmptyBuffer() {
        Assertions.assertThrows(InvalidModuleDescriptorException.class, () -> {
            ByteBuffer bb = ByteBuffer.allocate(0);
            ModuleDescriptor.read(bb);
        });
    }

    /**
     * Test ModuleDescriptor.read reading a module-info for java.base that has a non-0
     * length requires table.
     */
    @org.junit.jupiter.api.Test
    public void testReadOfJavaBaseWithRequires() {
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("java.base")
                .requires("other")
                .build();
        ByteBuffer bb = ModuleInfoWriter.toByteBuffer(descriptor);
        Assertions.assertThrows(InvalidModuleDescriptorException.class,
                     () -> ModuleDescriptor.read(bb));
    }

    /**
     * Test ModuleDescriptor.read reading a module-info with a zero length requires table
     * (no entry for java.base).
     */
    @org.junit.jupiter.api.Test
    public void testReadWithEmptyRequires() {
        // use non-strict builder to create module that does not require java.base
        ModuleDescriptor descriptor = JLMA.newModuleBuilder("m", false, Set.of()).build();
        ByteBuffer bb = ModuleInfoWriter.toByteBuffer(descriptor);
        Assertions.assertThrows(InvalidModuleDescriptorException.class,
                     () -> ModuleDescriptor.read(bb));
    }

    /**
     * Test ModuleDescriptor.read reading a module-info with a non-zero length requires
     * table that does not have entry for java.base.
     */
    @org.junit.jupiter.api.Test
    public void testReadWithNoRequiresBase() {
        // use non-strict builder to create module that does not require java.base
        ModuleDescriptor descriptor = JLMA.newModuleBuilder("m1", false, Set.of())
                .requires("m2")
                .build();
        ByteBuffer bb = ModuleInfoWriter.toByteBuffer(descriptor);
        Assertions.assertThrows(InvalidModuleDescriptorException.class,
                     () -> ModuleDescriptor.read(bb));
    }

    /**
     * Test ModuleDescriptor.read reading a module-info with a requires entry for
     * java.base with the ACC_SYNTHETIC flag set.
     */
    @org.junit.jupiter.api.Test
    public void testReadWithSynethticRequiresBase() {
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("m")
                .requires(Set.of(SYNTHETIC), "java.base")
                .build();
        ByteBuffer bb = ModuleInfoWriter.toByteBuffer(descriptor);
        Assertions.assertThrows(InvalidModuleDescriptorException.class,
                     () -> ModuleDescriptor.read(bb));
    }

    /**
     * Test ModuleDescriptor.read with a null parameter.
     */
    @org.junit.jupiter.api.Test
    public void testReadWithNull() throws Exception {
        Module base = Object.class.getModule();

        Assertions.assertThrows(NullPointerException.class,
                     () -> ModuleDescriptor.read((InputStream) null));
        Assertions.assertThrows(NullPointerException.class,
                     () -> ModuleDescriptor.read((ByteBuffer) null));

        try (InputStream in = base.getResourceAsStream("module-info.class")) {
            Assertions.assertThrows(NullPointerException.class,
                        () -> ModuleDescriptor.read(in, null));

            ByteBuffer bb = ByteBuffer.wrap(in.readAllBytes());
            Assertions.assertThrows(NullPointerException.class,
                         () -> ModuleDescriptor.read(bb, null));
        }
    }


    // equals/hashCode/compareTo/toString

    @org.junit.jupiter.api.Test
    public void testEqualsAndHashCode() {
        ModuleDescriptor md1 = ModuleDescriptor.newModule("m").build();
        ModuleDescriptor md2 = ModuleDescriptor.newModule("m").build();
        ValueAssertions.assertValueEquals(md1, md1);
        ValueAssertions.assertValueEquals(md1.hashCode(), md2.hashCode());
        Assertions.assertTrue(md1.compareTo(md2) == 0);
        Assertions.assertTrue(md2.compareTo(md1) == 0);
    }

    
    public Object[][] sortedModuleDescriptors() {
        return new Object[][]{

            { ModuleDescriptor.newModule("m2").build(),
              ModuleDescriptor.newModule("m1").build()
            },

            { ModuleDescriptor.newModule("m").version("2").build(),
              ModuleDescriptor.newModule("m").version("1").build()
            },

            { ModuleDescriptor.newModule("m").version("1").build(),
              ModuleDescriptor.newModule("m").build()
            },

            { ModuleDescriptor.newOpenModule("m").build(),
              ModuleDescriptor.newModule("m").build()
            },

        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("sortedModuleDescriptors")
    public void testCompare(ModuleDescriptor md1, ModuleDescriptor md2) {
        ValueAssertions.assertValueNotEquals(md1, md2);
        Assertions.assertTrue(md1.compareTo(md2) == 1);
        Assertions.assertTrue(md2.compareTo(md1) == -1);
    }

    @org.junit.jupiter.api.Test
    public void testToString() {
        String s = ModuleDescriptor.newModule("m1")
                .requires("m2")
                .exports("p1")
                .build()
                .toString();
        Assertions.assertTrue(s.contains("m1"));
        Assertions.assertTrue(s.contains("m2"));
        Assertions.assertTrue(s.contains("p1"));
    }

    @org.junit.jupiter.api.Test
    public void testRequiresTransitiveJavaBaseNotPermitted1() throws Exception {
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("foo")
                .requires(Set.of(Modifier.TRANSITIVE), "java.base")
                .build();

        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        ModuleInfoWriter.write(descriptor, baos);
        ByteBuffer bb = ByteBuffer.wrap(baos.toByteArray());

        ModuleDescriptor.read(bb, () -> Set.of("p", "q"));
    }

    @org.junit.jupiter.api.Test
    public void testRequiresTransitiveJavaBaseNotPermitted2() throws Exception {
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("foo")
                .requires(Set.of(Modifier.TRANSITIVE), "java.base")
                .build();

        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        ModuleInfoWriter.write(descriptor, baos);
        byte[] bytecode = baos.toByteArray();
        ByteBuffer bb = ByteBuffer.wrap(bytecode);
        setClassFileVersion(bb, ClassFile.JAVA_21_VERSION, -1);

        ModuleDescriptor.read(bb, () -> Set.of("p", "q"));
    }

    @org.junit.jupiter.api.Test
    public void testRequiresTransitiveJavaBasePermitted() throws Exception {
        ModuleDescriptor descriptor = ModuleDescriptor.newModule("foo")
                .requires(Set.of(Modifier.TRANSITIVE), "java.base")
                .build();

        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        ModuleInfoWriter.write(descriptor, baos);
        byte[] bytecode = baos.toByteArray();
        ByteBuffer bb = ByteBuffer.wrap(bytecode);
        setClassFileVersion(bb, -1, ClassFile.PREVIEW_MINOR_VERSION);

        descriptor = ModuleDescriptor.read(bb, () -> Set.of("p", "q"));

        ValueAssertions.assertValueEquals(descriptor.requires().size(), 1);
        Requires javaBase = descriptor.requires().iterator().next();
        ValueAssertions.assertValueEquals(javaBase.name(), "java.base");
        ValueAssertions.assertValueEquals(javaBase.modifiers(), Set.of(Modifier.TRANSITIVE));
    }

    /**Change the classfile versions of the provided classfile to the provided
     * values.
     *
     * @param bytecode the classfile content to modify
     * @param major the major classfile version to set,
     *              -1 if the existing version should be kept
     * @param minor the minor classfile version to set,
     *              -1 if the existing version should be kept
     */
    private void setClassFileVersion(ByteBuffer bb, int major, int minor) {
        if (minor != (-1)) {
            bb.putShort(4, (short) minor);
        }
        if (major != (-1)) {
            bb.putShort(6, (short) major);
        }
    }
}
