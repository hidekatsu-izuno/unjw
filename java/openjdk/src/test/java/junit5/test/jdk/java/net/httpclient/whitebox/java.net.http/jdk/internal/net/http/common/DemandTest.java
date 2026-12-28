/*
 * Copyright (c) 2017, Oracle and/or its affiliates. All rights reserved.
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

package jdk.internal.net.http.common;



import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.atomic.AtomicReference;


public class DemandTest {

    @org.junit.jupiter.api.Test
    public void test01() {
        Assertions.assertTrue(new Demand().isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test011() {
        Demand d = new Demand();
        d.increase(3);
        d.decreaseAndGet(3);
        Assertions.assertTrue(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test02() {
        Demand d = new Demand();
        d.increase(1);
        Assertions.assertFalse(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test03() {
        Demand d = new Demand();
        d.increase(3);
        ValueAssertions.assertValueEquals(d.decreaseAndGet(3), 3);
    }

    @org.junit.jupiter.api.Test
    public void test04() {
        Demand d = new Demand();
        d.increase(3);
        ValueAssertions.assertValueEquals(d.decreaseAndGet(5), 3);
    }

    @org.junit.jupiter.api.Test
    public void test05() {
        Demand d = new Demand();
        d.increase(7);
        ValueAssertions.assertValueEquals(d.decreaseAndGet(4), 4);
    }

    @org.junit.jupiter.api.Test
    public void test06() {
        Demand d = new Demand();
        ValueAssertions.assertValueEquals(d.decreaseAndGet(3), 0);
    }

    @org.junit.jupiter.api.Test
    public void test07() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Demand d = new Demand();
            d.increase(0);
        });
    }

    @org.junit.jupiter.api.Test
    public void test08() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Demand d = new Demand();
            d.increase(-1);
        });
    }

    @org.junit.jupiter.api.Test
    public void test09() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Demand d = new Demand();
            d.increase(10);
            d.decreaseAndGet(0);
        });
    }

    @org.junit.jupiter.api.Test
    public void test10() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Demand d = new Demand();
            d.increase(13);
            d.decreaseAndGet(-3);
        });
    }

    @org.junit.jupiter.api.Test
    public void test11() {
        Demand d = new Demand();
        d.increase(1);
        Assertions.assertTrue(d.tryDecrement());
    }

    @org.junit.jupiter.api.Test
    public void test12() {
        Demand d = new Demand();
        d.increase(2);
        Assertions.assertTrue(d.tryDecrement());
    }

    @org.junit.jupiter.api.Test
    public void test14() {
        Demand d = new Demand();
        Assertions.assertFalse(d.tryDecrement());
    }

    @org.junit.jupiter.api.Test
    public void test141() {
        Demand d = new Demand();
        d.increase(Long.MAX_VALUE);
        Assertions.assertFalse(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test142() {
        Demand d = new Demand();
        d.increase(Long.MAX_VALUE);
        d.increase(1);
        Assertions.assertFalse(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test143() {
        Demand d = new Demand();
        d.increase(Long.MAX_VALUE);
        d.increase(1);
        Assertions.assertFalse(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test144() {
        Demand d = new Demand();
        d.increase(Long.MAX_VALUE);
        d.increase(Long.MAX_VALUE);
        d.decreaseAndGet(3);
        d.decreaseAndGet(5);
        Assertions.assertFalse(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test145() {
        Demand d = new Demand();
        d.increase(Long.MAX_VALUE);
        d.decreaseAndGet(Long.MAX_VALUE);
        Assertions.assertTrue(d.isFulfilled());
    }

    @org.junit.jupiter.api.Test
    public void test15() throws InterruptedException {
        int N = Math.max(2, Runtime.getRuntime().availableProcessors() + 1);
        int M = ((N + 1) * N) / 2; // 1 + 2 + 3 + ... N
        Demand d = new Demand();
        d.increase(M);
        CyclicBarrier start = new CyclicBarrier(N);
        CountDownLatch stop = new CountDownLatch(N);
        AtomicReference<Throwable> error = new AtomicReference<>();
        for (int i = 0; i < N; i++) {
            int j = i + 1;
            new Thread(() -> {
                try {
                    start.await();
                } catch (Exception e) {
                    error.compareAndSet(null, e);
                }
                try {
                    ValueAssertions.assertValueEquals(d.decreaseAndGet(j), j);
                } catch (Throwable t) {
                    error.compareAndSet(null, t);
                } finally {
                    stop.countDown();
                }
            }).start();
        }
        stop.await();
        Assertions.assertTrue(d.isFulfilled());
        ValueAssertions.assertValueEquals(error.get(), null);
    }
}
