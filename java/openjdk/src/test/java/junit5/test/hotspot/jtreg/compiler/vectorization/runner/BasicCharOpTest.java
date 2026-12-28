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
 * @summary Vectorization test on basic char operations
 * @library /test/lib /
 *
 * @build jdk.test.whitebox.WhiteBox
 *        compiler.vectorization.runner.VectorizationTestRunner
 *
 * @run driver jdk.test.lib.helpers.ClassFileInstaller jdk.test.whitebox.WhiteBox
 * @run main/othervm -Xbootclasspath/a:.
 *                   -XX:+UnlockDiagnosticVMOptions
 *                   -XX:+WhiteBoxAPI
 *                   compiler.vectorization.runner.BasicCharOpTest
 *
 * @requires vm.compiler2.enabled
 */

package compiler.vectorization.runner;

import compiler.lib.ir_framework.*;

public class BasicCharOpTest extends VectorizationTestRunner {

    private static final int SIZE = 543;

    private char[] a;
    private char[] b;
    private char[] c;
    private int[] idx;

    public BasicCharOpTest() {
        a = new char[SIZE];
        b = new char[SIZE];
        c = new char[SIZE];
        idx = new int[SIZE];
        for (int i = 0; i < SIZE; i++) {
            a[i] = (char) (20 * i);
            b[i] = (char) (i + 44444);
            c[i] = (char) 10000;
            idx[i] = i;
        }
    }

    // ---------------- Arithmetic ----------------
    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.SUB_VS, ">0"})
    public char[] vectorNeg() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) -a[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "ssse3", "true", "rvv", "true"},
        counts = {IRNode.STORE_VECTOR, ">0"})
    @IR(failOn = {IRNode.ABS_VI, IRNode.ABS_VB, IRNode.ABS_VL}) // AVS_VC does not exist
    public char[] vectorAbs() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) Math.abs(a[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.ADD_VS, ">0"}) // char add same as for short
    public char[] vectorAdd() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] + b[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.SUB_VS, ">0"})
    public char[] vectorSub() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] - b[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.MUL_VS, ">0"})
    public char[] vectorMul() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] * b[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.MUL_VS, ">0",
                  IRNode.ADD_VS, ">0"}) // char add same as for short
    public char[] vectorMulAdd() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (c[i] + a[i] * b[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.MUL_VS, ">0", IRNode.SUB_VS, ">0"})
    public char[] vectorMulSub() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (c[i] - a[i] * b[i]);
        }
        return res;
    }

    // ---------------- Logic ----------------
    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.XOR_VS, ">0"})
    public char[] vectorNot() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) ~a[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.AND_VS, ">0"})
    public char[] vectorAnd() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] & b[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.OR_VS, ">0"})
    public char[] vectorOr() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] | b[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.XOR_VS, ">0"})
    public char[] vectorXor() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] ^ b[i]);
        }
        return res;
    }

    // ---------------- Shift ----------------
    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.LSHIFT_VC, ">0"})
    public char[] vectorShiftLeft() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] << 3);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.URSHIFT_VC, ">0"})
    public char[] vectorSignedShiftRight() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] >> 2);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.URSHIFT_VC, ">0"})
    public char[] vectorUnsignedShiftRight() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (char) (a[i] >>> 5);
        }
        return res;
    }

    // ------------- ReverseBytes -------------
    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "avx2", "true", "zvbb", "true"},
        counts = {IRNode.REVERSE_BYTES_VS, ">0"})
    public char[] reverseBytesWithChar() {
        char[] res = new char[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Character.reverseBytes(a[i]);
        }
        return res;
    }

    @Test
    // Note that reverseBytes cannot be vectorized if the vector element
    // type doesn't match the caller's class type.
    @IR(failOn = {IRNode.STORE_VECTOR})
    public int[] reverseBytesWithInt() {
        int[] res = new int[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Character.reverseBytes((char) idx[i]);
        }
        return res;
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorNeg() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorNeg");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorNeg();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorNeg()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorAbs() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorAbs");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorAbs();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorAbs()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorAdd() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorAdd");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorAdd();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorAdd()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorSub() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorSub");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorSub();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorSub()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorMul() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMul");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMul();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMul()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorMulAdd() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMulAdd");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMulAdd();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMulAdd()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorMulSub() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMulSub");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMulSub();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMulSub()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorNot() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorNot");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorNot();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorNot()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorAnd() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorAnd");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorAnd();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorAnd()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorOr() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorOr");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorOr();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorOr()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorXor() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorXor");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorXor();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorXor()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorShiftLeft() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorShiftLeft");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorShiftLeft();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorShiftLeft()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorSignedShiftRight() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorSignedShiftRight");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorSignedShiftRight();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorSignedShiftRight()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorUnsignedShiftRight() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorUnsignedShiftRight");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorUnsignedShiftRight();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorUnsignedShiftRight()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_reverseBytesWithChar() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("reverseBytesWithChar");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = reverseBytesWithChar();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, reverseBytesWithChar()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_reverseBytesWithInt() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("reverseBytesWithInt");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = reverseBytesWithInt();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, reverseBytesWithInt()));
    }
}
