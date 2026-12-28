/*
 * Copyright (c) 2013, 2018, Oracle and/or its affiliates. All rights reserved.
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

/* @test
 * @bug 8195649
 * @summary Basic functional test of Optional
 * @author Mike Duigou
 * @build ObscureException
 * @run testng Basic
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.List;
import java.util.NoSuchElementException;
import java.util.Optional;
import java.util.concurrent.atomic.AtomicBoolean;

import static java.util.stream.Collectors.toList;



public class Basic {

    /**
     * Checks a block of assertions over an empty Optional.
     */
    void checkEmpty(Optional<String> empty) {
        Assertions.assertTrue(empty.equals(Optional.empty()));
        Assertions.assertTrue(Optional.empty().equals(empty));
        Assertions.assertFalse(empty.equals(Optional.of("unexpected")));
        Assertions.assertFalse(Optional.of("unexpected").equals(empty));
        Assertions.assertFalse(empty.equals("unexpected"));

        Assertions.assertFalse(empty.isPresent());
        Assertions.assertTrue(empty.isEmpty());
        ValueAssertions.assertValueEquals(empty.hashCode(), 0);
        ValueAssertions.assertValueEquals(empty.orElse("x"), "x");
        ValueAssertions.assertValueEquals(empty.orElseGet(() -> "y"), "y");

        Assertions.assertThrows(NoSuchElementException.class, () -> empty.get());
        Assertions.assertThrows(NoSuchElementException.class, () -> empty.orElseThrow());
        Assertions.assertThrows(ObscureException.class,       () -> empty.orElseThrow(ObscureException::new));

        var b = new AtomicBoolean();
        empty.ifPresent(s -> b.set(true));
        Assertions.assertFalse(b.get());

        var b1 = new AtomicBoolean(false);
        var b2 = new AtomicBoolean(false);
        empty.ifPresentOrElse(s -> b1.set(true), () -> b2.set(true));
        Assertions.assertFalse(b1.get());
        Assertions.assertTrue(b2.get());

        ValueAssertions.assertValueEquals(empty.toString(), "Optional.empty");
    }

    /**
     * Checks a block of assertions over an Optional that is expected to
     * have a particular value present.
     */
    void checkPresent(Optional<String> opt, String expected) {
        Assertions.assertFalse(opt.equals(Optional.empty()));
        Assertions.assertFalse(Optional.empty().equals(opt));
        Assertions.assertTrue(opt.equals(Optional.of(expected)));
        Assertions.assertTrue(Optional.of(expected).equals(opt));
        Assertions.assertFalse(opt.equals(Optional.of("unexpected")));
        Assertions.assertFalse(Optional.of("unexpected").equals(opt));
        Assertions.assertFalse(opt.equals("unexpected"));

        Assertions.assertTrue(opt.isPresent());
        Assertions.assertFalse(opt.isEmpty());
        ValueAssertions.assertValueEquals(opt.hashCode(), expected.hashCode());
        ValueAssertions.assertValueEquals(opt.orElse("unexpected"), expected);
        ValueAssertions.assertValueEquals(opt.orElseGet(() -> "unexpected"), expected);

        ValueAssertions.assertValueEquals(opt.get(), expected);
        ValueAssertions.assertValueEquals(opt.orElseThrow(), expected);
        ValueAssertions.assertValueEquals(opt.orElseThrow(ObscureException::new), expected);

        var b = new AtomicBoolean(false);
        opt.ifPresent(s -> b.set(true));
        Assertions.assertTrue(b.get());

        var b1 = new AtomicBoolean(false);
        var b2 = new AtomicBoolean(false);
        opt.ifPresentOrElse(s -> b1.set(true), () -> b2.set(true));
        Assertions.assertTrue(b1.get());
        Assertions.assertFalse(b2.get());

        ValueAssertions.assertValueEquals(opt.toString(), "Optional[" + expected + "]");
    }

    @org.junit.jupiter.api.Test
    public void testEmpty() {
        checkEmpty(Optional.empty());
    }

    @org.junit.jupiter.api.Test
    public void testOfNull() {
        Assertions.assertThrows(NullPointerException.class, () -> Optional.of(null));
    }

    @org.junit.jupiter.api.Test
    public void testOfPresent() {
        checkPresent(Optional.of("xyzzy"), "xyzzy");
    }

    @org.junit.jupiter.api.Test
    public void testOfNullableNull() {
        checkEmpty(Optional.ofNullable(null));
    }

    @org.junit.jupiter.api.Test
    public void testOfNullablePresent() {
        checkPresent(Optional.ofNullable("xyzzy"), "xyzzy");
    }

    @org.junit.jupiter.api.Test
    public void testFilterEmpty() {
        checkEmpty(Optional.<String>empty().filter(s -> { Assertions.fail(); return true; }));
    }

    @org.junit.jupiter.api.Test
    public void testFilterFalse() {
        checkEmpty(Optional.of("xyzzy").filter(s -> s.equals("plugh")));
    }

    @org.junit.jupiter.api.Test
    public void testFilterTrue() {
        checkPresent(Optional.of("xyzzy").filter(s -> s.equals("xyzzy")), "xyzzy");
    }

    @org.junit.jupiter.api.Test
    public void testMapEmpty() {
        checkEmpty(Optional.empty().map(s -> { Assertions.fail(); return ""; }));
    }

    @org.junit.jupiter.api.Test
    public void testMapPresent() {
        checkPresent(Optional.of("xyzzy").map(s -> s.replace("xyzzy", "plugh")), "plugh");
    }

    @org.junit.jupiter.api.Test
    public void testFlatMapEmpty() {
        checkEmpty(Optional.empty().flatMap(s -> { Assertions.fail(); return Optional.of(""); }));
    }

    @org.junit.jupiter.api.Test
    public void testFlatMapPresentReturnEmpty() {
        checkEmpty(Optional.of("xyzzy")
                           .flatMap(s -> { ValueAssertions.assertValueEquals(s, "xyzzy"); return Optional.empty(); }));
    }

    @org.junit.jupiter.api.Test
    public void testFlatMapPresentReturnPresent() {
        checkPresent(Optional.of("xyzzy")
                             .flatMap(s -> { ValueAssertions.assertValueEquals(s, "xyzzy"); return Optional.of("plugh"); }),
                     "plugh");
    }

    @org.junit.jupiter.api.Test
    public void testOrEmptyEmpty() {
        checkEmpty(Optional.<String>empty().or(() -> Optional.empty()));
    }

    @org.junit.jupiter.api.Test
    public void testOrEmptyPresent() {
        checkPresent(Optional.<String>empty().or(() -> Optional.of("plugh")), "plugh");
    }

    @org.junit.jupiter.api.Test
    public void testOrPresentDontCare() {
        checkPresent(Optional.of("xyzzy").or(() -> { Assertions.fail(); return Optional.of("plugh"); }), "xyzzy");
    }

    @org.junit.jupiter.api.Test
    public void testStreamEmpty() {
        ValueAssertions.assertValueEquals(Optional.empty().stream().collect(toList()), List.of());
    }

    @org.junit.jupiter.api.Test
    public void testStreamPresent() {
        ValueAssertions.assertValueEquals(Optional.of("xyzzy").stream().collect(toList()), List.of("xyzzy"));
    }
}
