/*
 * Copyright (c) 2012, 2013, Oracle and/or its affiliates. All rights reserved.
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

/*
 * This file is available under and governed by the GNU General Public
 * License version 2 only, as published by the Free Software Foundation.
 * However, the following notice accompanied the original version of this
 * file:
 *
 * Copyright (c) 2008-2012 Stephen Colebourne & Michael Nascimento Santos
 *
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are met:
 *
 *  * Redistributions of source code must retain the above copyright notice,
 *    this list of conditions and the following disclaimer.
 *
 *  * Redistributions in binary form must reproduce the above copyright notice,
 *    this list of conditions and the following disclaimer in the documentation
 *    and/or other materials provided with the distribution.
 *
 *  * Neither the name of JSR-310 nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
 * "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
 * LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
 * A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
 * EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
 * PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
 * PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
 * LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
 * SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */
package tck.java.time;


import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;



/**
 * Test system clock.
 */

public class TCKClock_System extends AbstractTCKTest {

    private static final ZoneId MOSCOW = ZoneId.of("Europe/Moscow");
    private static final ZoneId PARIS = ZoneId.of("Europe/Paris");

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_instant() {
        Clock system = Clock.systemUTC();
        ValueAssertions.assertValueEquals(system.getZone(), ZoneOffset.UTC);
        for (int i = 0; i < 10000; i++) {
            // assume can eventually get these within 10 milliseconds
            Instant instant = system.instant();
            long systemMillis = System.currentTimeMillis();
            if (systemMillis - instant.toEpochMilli() < 10) {
                return;  // success
            }
        }
        Assertions.fail();
    }

    @org.junit.jupiter.api.Test
    public void test_millis() {
        Clock system = Clock.systemUTC();
        ValueAssertions.assertValueEquals(system.getZone(), ZoneOffset.UTC);
        for (int i = 0; i < 10000; i++) {
            // assume can eventually get these within 10 milliseconds
            long instant = system.millis();
            long systemMillis = System.currentTimeMillis();
            if (systemMillis - instant < 10) {
                return;  // success
            }
        }
        Assertions.fail();
    }

    //-------------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_systemUTC() {
        Clock test = Clock.systemUTC();
        ValueAssertions.assertValueEquals(test.getZone(), ZoneOffset.UTC);
        ValueAssertions.assertValueEquals(test, Clock.system(ZoneOffset.UTC));
    }

    @org.junit.jupiter.api.Test
    public void test_systemDefaultZone() {
        Clock test = Clock.systemDefaultZone();
        ValueAssertions.assertValueEquals(test.getZone(), ZoneId.systemDefault());
        ValueAssertions.assertValueEquals(test, Clock.system(ZoneId.systemDefault()));
    }

    @org.junit.jupiter.api.Test
    public void test_system_ZoneId() {
        Clock test = Clock.system(PARIS);
        ValueAssertions.assertValueEquals(test.getZone(), PARIS);
    }

    @org.junit.jupiter.api.Test
    public void test_zoneId_nullZoneId() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Clock.system(null);
        });
    }

    //-------------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_withZone() {
        Clock test = Clock.system(PARIS);
        Clock changed = test.withZone(MOSCOW);
        ValueAssertions.assertValueEquals(test.getZone(), PARIS);
        ValueAssertions.assertValueEquals(changed.getZone(), MOSCOW);
    }

    @org.junit.jupiter.api.Test
    public void test_withZone_equal() {
        Clock test = Clock.system(PARIS);
        Clock changed = test.withZone(PARIS);
        ValueAssertions.assertValueEquals(changed.getZone(), PARIS);
    }

    @org.junit.jupiter.api.Test
    public void test_withZone_fromUTC() {
        Clock test = Clock.systemUTC();
        Clock changed = test.withZone(PARIS);
        ValueAssertions.assertValueEquals(changed.getZone(), PARIS);
    }

    @org.junit.jupiter.api.Test
    public void test_withZone_null() {
        Assertions.assertThrows(NullPointerException.class, () -> {
            Clock.systemUTC().withZone(null);
        });
    }

    //-----------------------------------------------------------------------
    @org.junit.jupiter.api.Test
    public void test_equals() {
        Clock a = Clock.systemUTC();
        Clock b = Clock.systemUTC();
        ValueAssertions.assertValueEquals(a.equals(a), true);
        ValueAssertions.assertValueEquals(a.equals(b), true);
        ValueAssertions.assertValueEquals(b.equals(a), true);
        ValueAssertions.assertValueEquals(b.equals(b), true);

        Clock c = Clock.system(PARIS);
        Clock d = Clock.system(PARIS);
        ValueAssertions.assertValueEquals(c.equals(c), true);
        ValueAssertions.assertValueEquals(c.equals(d), true);
        ValueAssertions.assertValueEquals(d.equals(c), true);
        ValueAssertions.assertValueEquals(d.equals(d), true);

        ValueAssertions.assertValueEquals(a.equals(c), false);
        ValueAssertions.assertValueEquals(c.equals(a), false);

        ValueAssertions.assertValueEquals(a.equals(null), false);
        ValueAssertions.assertValueEquals(a.equals("other type"), false);
        ValueAssertions.assertValueEquals(a.equals(Clock.fixed(Instant.now(), ZoneOffset.UTC)), false);
    }

    @org.junit.jupiter.api.Test
    public void test_hashCode() {
        Clock a = Clock.system(ZoneOffset.UTC);
        Clock b = Clock.system(ZoneOffset.UTC);
        ValueAssertions.assertValueEquals(a.hashCode(), a.hashCode());
        ValueAssertions.assertValueEquals(a.hashCode(), b.hashCode());

        Clock c = Clock.system(PARIS);
        ValueAssertions.assertValueEquals(a.hashCode() == c.hashCode(), false);
    }

}
