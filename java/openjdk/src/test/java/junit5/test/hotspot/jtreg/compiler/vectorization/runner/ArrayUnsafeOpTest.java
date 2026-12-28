/*
 * Copyright (c) 2022, 2023, Arm Limited. All rights reserved.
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
 * @test
 * @summary Vectorization test on array unsafe operations
 * @library /test/lib /
 *
 * @build jdk.test.whitebox.WhiteBox
 *        compiler.vectorization.runner.VectorizationTestRunner
 *
 * @run driver jdk.test.lib.helpers.ClassFileInstaller jdk.test.whitebox.WhiteBox
 * @run main/othervm -Xbootclasspath/a:.
 *                   -XX:+UnlockDiagnosticVMOptions
 *                   -XX:+WhiteBoxAPI
 *                   compiler.vectorization.runner.ArrayUnsafeOpTest
 *
 * @requires vm.compiler2.enabled
 */

package compiler.vectorization.runner;

import compiler.lib.ir_framework.*;

import java.lang.reflect.Field;

import sun.misc.Unsafe;

public class ArrayUnsafeOpTest extends VectorizationTestRunner {

    private static final int SIZE = 543;

    private static Unsafe unsafe;

    public ArrayUnsafeOpTest() throws Exception {
        Class klass = Unsafe.class;
        Field field = klass.getDeclaredField("theUnsafe");
        field.setAccessible(true);
        unsafe = (Unsafe) field.get(null);
    }

    @Test
    public byte[] arrayUnsafeFill() {
        byte[] res = new byte[SIZE];
        for (int i = 0; i < 500; i++) {
            unsafe.putByte(res, i + 24, (byte) i);
        }
        return res;
    }

    @Test
    public byte[] arrayUnsafeFillWithOneAddp() {
        byte[] res = new byte[SIZE];
        for (int i = 123; i < 500; i++) {
            unsafe.putByte(res, i, (byte) i);
        }
        return res;
    }

    @Test
    // Note that this case cannot be vectorized since data dependence
    // exists between two unsafe stores of different types on the same
    // array reference.
    public int[] arrayUnsafeFillTypeMismatch() {
        int[] res = new int[SIZE];
        for (int i = 0; i < 500; i++) {
            unsafe.putByte(res, i + 24, (byte) i);
            unsafe.putShort(res, i + 28, (short) 0);
        }
        return res;
    }

    @Test
    // Note that this case cannot be vectorized since data dependence
    // exists between adjacent iterations. (The memory address storing
    // an int array is not increased by 4 per iteration.)
    @IR(failOn = {IRNode.STORE_VECTOR})
    public int[] arrayUnsafeFillAddrIncrMismatch() {
        int[] res = new int[SIZE];
        for (int i = 0; i < 500; i++) {
            unsafe.putInt(res, i + 24, i);
        }
        return res;
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_arrayUnsafeFill() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("arrayUnsafeFill");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = arrayUnsafeFill();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, arrayUnsafeFill()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_arrayUnsafeFillWithOneAddp() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("arrayUnsafeFillWithOneAddp");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = arrayUnsafeFillWithOneAddp();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, arrayUnsafeFillWithOneAddp()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_arrayUnsafeFillTypeMismatch() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("arrayUnsafeFillTypeMismatch");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = arrayUnsafeFillTypeMismatch();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, arrayUnsafeFillTypeMismatch()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_arrayUnsafeFillAddrIncrMismatch() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("arrayUnsafeFillAddrIncrMismatch");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = arrayUnsafeFillAddrIncrMismatch();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, arrayUnsafeFillAddrIncrMismatch()));
    }
}
