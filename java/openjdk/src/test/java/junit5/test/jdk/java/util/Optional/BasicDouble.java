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
 * @summary Basic functional test of OptionalDouble
 * @author Mike Duigou
 * @build ObscureException
 * @run testng BasicDouble
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.NoSuchElementException;
import java.util.OptionalDouble;
import java.util.concurrent.atomic.AtomicBoolean;



public class BasicDouble {
    static final double DOUBLEVAL = Math.PI;
    static final double UNEXPECTED = 6.62607004E-34;

    /**
     * Checks a block of assertions over an empty OptionalDouble.
     */
    void checkEmpty(OptionalDouble empty) {
        Assertions.assertTrue(empty.equals(OptionalDouble.empty()));
        Assertions.assertTrue(OptionalDouble.empty().equals(empty));
        Assertions.assertFalse(empty.equals(OptionalDouble.of(UNEXPECTED)));
        Assertions.assertFalse(OptionalDouble.of(UNEXPECTED).equals(empty));
        Assertions.assertFalse(empty.equals("unexpected"));

        Assertions.assertFalse(empty.isPresent());
        Assertions.assertTrue(empty.isEmpty());
        ValueAssertions.assertValueEquals(empty.hashCode(), 0);
        ValueAssertions.assertValueEquals(empty.orElse(UNEXPECTED), UNEXPECTED);
        ValueAssertions.assertValueEquals(empty.orElseGet(() -> UNEXPECTED), UNEXPECTED);

        Assertions.assertThrows(NoSuchElementException.class, () -> empty.getAsDouble());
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

        ValueAssertions.assertValueEquals(empty.toString(), "OptionalDouble.empty");
    }

    /**
     * Checks a block of assertions over an OptionalDouble that is expected to
     * have a particular value present.
     */
    void checkPresent(OptionalDouble opt, double expected) {
        Assertions.assertFalse(opt.equals(OptionalDouble.empty()));
        Assertions.assertFalse(OptionalDouble.empty().equals(opt));
        Assertions.assertTrue(opt.equals(OptionalDouble.of(expected)));
        Assertions.assertTrue(OptionalDouble.of(expected).equals(opt));
        Assertions.assertFalse(opt.equals(OptionalDouble.of(UNEXPECTED)));
        Assertions.assertFalse(OptionalDouble.of(UNEXPECTED).equals(opt));
        Assertions.assertFalse(opt.equals("unexpected"));

        Assertions.assertTrue(opt.isPresent());
        Assertions.assertFalse(opt.isEmpty());
        ValueAssertions.assertValueEquals(opt.hashCode(), Double.hashCode(expected));
        ValueAssertions.assertValueEquals(opt.orElse(UNEXPECTED), expected);
        ValueAssertions.assertValueEquals(opt.orElseGet(() -> UNEXPECTED), expected);

        ValueAssertions.assertValueEquals(opt.getAsDouble(), expected);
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

        ValueAssertions.assertValueEquals(opt.toString(), "OptionalDouble[" + expected + "]");
    }

    @org.junit.jupiter.api.Test
    public void testEmpty() {
        checkEmpty(OptionalDouble.empty());
    }

    @org.junit.jupiter.api.Test
    public void testPresent() {
        checkPresent(OptionalDouble.of(DOUBLEVAL), DOUBLEVAL);
    }

    @org.junit.jupiter.api.Test
    public void testStreamEmpty() {
        ValueAssertions.assertValueEquals(OptionalDouble.empty().stream().toArray(), new double[] { });
    }

    @org.junit.jupiter.api.Test
    public void testStreamPresent() {
        ValueAssertions.assertValueEquals(OptionalDouble.of(DOUBLEVAL).stream().toArray(), new double[] { DOUBLEVAL });
    }
}
