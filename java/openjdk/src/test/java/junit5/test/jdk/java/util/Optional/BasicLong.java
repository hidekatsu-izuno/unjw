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
 * @summary Basic functional test of OptionalLong
 * @author Mike Duigou
 * @build ObscureException
 * @run testng BasicLong
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.NoSuchElementException;
import java.util.OptionalLong;
import java.util.concurrent.atomic.AtomicBoolean;



public class BasicLong {
    static final long LONGVAL = 2_305_843_008_139_952_128L;
    static final long UNEXPECTED = 0xFEEDBEEFCAFEBABEL;

    /**
     * Checks a block of assertions over an empty OptionalLong.
     */
    void checkEmpty(OptionalLong empty) {
        Assertions.assertTrue(empty.equals(OptionalLong.empty()));
        Assertions.assertTrue(OptionalLong.empty().equals(empty));
        Assertions.assertFalse(empty.equals(OptionalLong.of(UNEXPECTED)));
        Assertions.assertFalse(OptionalLong.of(UNEXPECTED).equals(empty));
        Assertions.assertFalse(empty.equals("unexpected"));

        Assertions.assertFalse(empty.isPresent());
        Assertions.assertTrue(empty.isEmpty());
        ValueAssertions.assertValueEquals(empty.hashCode(), 0);
        ValueAssertions.assertValueEquals(empty.orElse(UNEXPECTED), UNEXPECTED);
        ValueAssertions.assertValueEquals(empty.orElseGet(() -> UNEXPECTED), UNEXPECTED);

        Assertions.assertThrows(NoSuchElementException.class, () -> empty.getAsLong());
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

        ValueAssertions.assertValueEquals(empty.toString(), "OptionalLong.empty");
    }

    /**
     * Checks a block of assertions over an OptionalLong that is expected to
     * have a particular value present.
     */
    void checkPresent(OptionalLong opt, long expected) {
        Assertions.assertFalse(opt.equals(OptionalLong.empty()));
        Assertions.assertFalse(OptionalLong.empty().equals(opt));
        Assertions.assertTrue(opt.equals(OptionalLong.of(expected)));
        Assertions.assertTrue(OptionalLong.of(expected).equals(opt));
        Assertions.assertFalse(opt.equals(OptionalLong.of(UNEXPECTED)));
        Assertions.assertFalse(OptionalLong.of(UNEXPECTED).equals(opt));
        Assertions.assertFalse(opt.equals("unexpected"));

        Assertions.assertTrue(opt.isPresent());
        Assertions.assertFalse(opt.isEmpty());
        ValueAssertions.assertValueEquals(opt.hashCode(), Long.hashCode(expected));
        ValueAssertions.assertValueEquals(opt.orElse(UNEXPECTED), expected);
        ValueAssertions.assertValueEquals(opt.orElseGet(() -> UNEXPECTED), expected);

        ValueAssertions.assertValueEquals(opt.getAsLong(), expected);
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

        ValueAssertions.assertValueEquals(opt.toString(), "OptionalLong[" + expected + "]");
    }

    @org.junit.jupiter.api.Test
    public void testEmpty() {
        checkEmpty(OptionalLong.empty());
    }

    @org.junit.jupiter.api.Test
    public void testPresent() {
        checkPresent(OptionalLong.of(LONGVAL), LONGVAL);
    }

    @org.junit.jupiter.api.Test
    public void testStreamEmpty() {
        ValueAssertions.assertValueEquals(OptionalLong.empty().stream().toArray(), new long[] { });
    }

    @org.junit.jupiter.api.Test
    public void testStreamPresent() {
        ValueAssertions.assertValueEquals(OptionalLong.of(LONGVAL).stream().toArray(), new long[] { LONGVAL });
    }
}
