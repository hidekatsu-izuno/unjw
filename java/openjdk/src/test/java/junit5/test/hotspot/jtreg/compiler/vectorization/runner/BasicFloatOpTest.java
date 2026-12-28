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
 * @summary Vectorization test on basic float operations
 * @library /test/lib /
 *
 * @build jdk.test.whitebox.WhiteBox
 *        compiler.vectorization.runner.VectorizationTestRunner
 *
 * @run driver jdk.test.lib.helpers.ClassFileInstaller jdk.test.whitebox.WhiteBox
 * @run main/othervm -Xbootclasspath/a:.
 *                   -XX:+UnlockDiagnosticVMOptions
 *                   -XX:+WhiteBoxAPI
 *                   compiler.vectorization.runner.BasicFloatOpTest
 *
 * @requires (os.simpleArch == "x64") | (os.simpleArch == "aarch64") | (os.simpleArch == "riscv64")
 * @requires vm.compiler2.enabled
 */

package compiler.vectorization.runner;

import compiler.lib.ir_framework.*;
import java.util.Random;

public class BasicFloatOpTest extends VectorizationTestRunner {

    private static final int SIZE = 543;

    private float[] a;
    private float[] b;
    private float[] c;
    private float[] d;
    private float[] e;

    public BasicFloatOpTest() {
        // Positive test values                       sign |   exponent | mantisa
        float smallPositive   = Float.intBitsToFloat(0<<31 | 0x3f << 23 | 0x30000f);
        float positive        = Float.intBitsToFloat(0<<31 | 0x7f << 23 | 0x30000f);
        float bigPositive     = Float.intBitsToFloat(0<<31 | 0x7f << 23 | 0x30100f);
        float biggerPositive  = Float.intBitsToFloat(0<<31 | 0xfe << 23 | 0x30000f);
        float maxPositive     = Float.MAX_VALUE;

        // Special positive
        float nan1  = Float.intBitsToFloat(0<<31 | 0xff << 23 | 0x7fffff);
        float nan2  = Float.intBitsToFloat(0<<31 | 0xff << 23 | 0x30000f);
        float inf   = Float.intBitsToFloat(0<<31 | 0xff << 23);
        float zero  = 0.0f;

        // Negative test values                       sign |   exponent | mantisa
        float smallNegative   = Float.intBitsToFloat(1<<31 | 0x03 << 23 | 0x30000f);
        float negative        = Float.intBitsToFloat(1<<31 | 0x83 << 23 | 0x30100f);
        float bigNegative     = Float.intBitsToFloat(1<<31 | 0x83 << 23 | 0x30000f);
        float biggerNegative  = Float.intBitsToFloat(1<<31 | 0x86 << 23 | 0x30000f);
        float maxNegative     = Float.intBitsToFloat(1<<31 | 0xfe << 23 | 0x7fffff);

        // Special negative
        float nNan1  = Float.intBitsToFloat(1<<31 | 0xff << 23 | 0x7fffff);
        float nNan2  = Float.intBitsToFloat(1<<31 | 0xff << 23 | 0x30000f);
        float nInf   = Float.intBitsToFloat(1<<31 | 0xff << 23);
        float nZero  = -0.0f;

        float[] orderedList = new float[] {
            nInf, maxNegative, biggerNegative, bigNegative, negative, smallNegative, nZero,
            zero, smallPositive, positive, bigPositive, biggerPositive, maxPositive, inf
        };

        float[] NaNs = new float[] {
            nan1, nan2, nNan1, nNan2
        };

        float[] numberList = new float[] {
            nInf, maxNegative, biggerNegative, bigNegative, negative, smallNegative, nZero,
            zero, smallPositive, positive, bigPositive, biggerPositive, maxPositive, inf,
            nan1, nan2, nNan1, nNan2
        };

        Random rnd = new Random(11);
        a = new float[SIZE];
        b = new float[SIZE];
        c = new float[SIZE];
        d = new float[SIZE];
        e = new float[SIZE];

        for (int i = 0; i < SIZE;) {
            for (int j = 0; j < numberList.length && i < SIZE; j++, i++) {
                for (int k = j; k < numberList.length && i < SIZE; k++, i++) {
                    if (rnd.nextBoolean()) {
                        d[i] = numberList[j];
                        e[i] = numberList[k];
                    } else {
                        d[i] = numberList[k];
                        e[i] = numberList[j];
                    }
                }
            }
        }

        for (int i = 0; i < SIZE; i++) {
            a[i] = 850.0f * i + 22222.22f;
            b[i] = -12345.678f;
            c[i] = -1.23456e7f;
        }
    }

    // ---------------- Arithmetic ----------------
    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse", "true", "rvv", "true"},
        counts = {IRNode.NEG_VF, ">0"})
    public float[] vectorNeg() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = -a[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse", "true", "rvv", "true"},
        counts = {IRNode.ABS_VF, ">0"})
    public float[] vectorAbs() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.abs(a[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "avx", "true", "rvv", "true"},
        counts = {IRNode.SQRT_VF, ">0"})
    public float[] vectorSqrt() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = (float) Math.sqrt(a[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.ADD_VF, ">0"})
    public float[] vectorAdd() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = a[i] + b[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.SUB_VF, ">0"})
    public float[] vectorSub() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = a[i] - b[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.MUL_VF, ">0"})
    public float[] vectorMul() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = a[i] * b[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "sse2", "true", "rvv", "true"},
        counts = {IRNode.DIV_VF, ">0"})
    public float[] vectorDiv() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = a[i] / b[i];
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "avx", "true", "rvv", "true"},
        counts = {IRNode.MAX_VF, ">0"})
    public float[] vectorMax() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.max(d[i], e[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeatureOr = {"asimd", "true", "avx", "true", "rvv", "true"},
        counts = {IRNode.MIN_VF, ">0"})
    public float[] vectorMin() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.min(d[i], e[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeature = {"asimd", "true"},
        counts = {IRNode.FMA_VF, ">0", IRNode.VFMLA, ">0"})
    @IR(applyIfCPUFeatureAnd = {"fma", "true", "avx", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"rvv", "true"}, applyIf = {"UseFMA", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    public float[] vectorMulAdd() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.fma(a[i], b[i], c[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeature = {"asimd", "true"},
        counts = {IRNode.FMA_VF, ">0", IRNode.VFMLS, ">0"})
    @IR(applyIfCPUFeatureAnd = {"fma", "true", "avx", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"rvv", "true"}, applyIf = {"UseFMA", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    public float[] vectorMulSub1() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.fma(-a[i], b[i], c[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeature = {"asimd", "true"},
        counts = {IRNode.FMA_VF, ">0", IRNode.VFMLS, ">0"})
    @IR(applyIfCPUFeatureAnd = {"fma", "true", "avx", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"rvv", "true"}, applyIf = {"UseFMA", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    public float[] vectorMulSub2() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.fma(a[i], -b[i], c[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeature = {"asimd", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"sve", "true"},
        counts = {IRNode.VFNMLA, ">0"})
    @IR(applyIfCPUFeatureAnd = {"fma", "true", "avx", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"rvv", "true"}, applyIf = {"UseFMA", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    public float[] vectorNegateMulAdd1() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.fma(-a[i], b[i], -c[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeature = {"asimd", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"sve", "true"},
        counts = {IRNode.VFNMLA, ">0"})
    @IR(applyIfCPUFeatureAnd = {"fma", "true", "avx", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"rvv", "true"}, applyIf = {"UseFMA", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    public float[] vectorNegateMulAdd2() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.fma(a[i], -b[i], -c[i]);
        }
        return res;
    }

    @Test
    @IR(applyIfCPUFeature = {"asimd", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeatureAnd = {"fma", "true", "avx", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    @IR(applyIfCPUFeature = {"rvv", "true"}, applyIf = {"UseFMA", "true"},
        counts = {IRNode.FMA_VF, ">0"})
    public float[] vectorNegateMulSub() {
        float[] res = new float[SIZE];
        for (int i = 0; i < SIZE; i++) {
            res[i] = Math.fma(a[i], b[i], -c[i]);
        }
        return res;
    }

    // ---------------- Reduction ----------------
    @Test
    public float reductionAdd() {
        float res = 0.0f;
        for (int i = 0; i < SIZE; i++) {
            res += a[i];
        }
        return res;
    }

    @Test
    public float reductionMax() {
        float res = Float.MIN_VALUE;
        for (int i = 0; i < SIZE; i++) {
            res = Math.max(res, a[i]);
        }
        return res;
    }

    @Test
    public float reductionMin() {
        float res = Float.MAX_VALUE;
        for (int i = 0; i < SIZE; i++) {
            res = Math.min(res, a[i]);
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
    void verify_vectorSqrt() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorSqrt");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorSqrt();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorSqrt()));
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
    void verify_vectorDiv() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorDiv");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorDiv();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorDiv()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorMax() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMax");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMax();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMax()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorMin() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMin");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMin();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMin()));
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
    void verify_vectorMulSub1() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMulSub1");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMulSub1();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMulSub1()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorMulSub2() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorMulSub2");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorMulSub2();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorMulSub2()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorNegateMulAdd1() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorNegateMulAdd1");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorNegateMulAdd1();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorNegateMulAdd1()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorNegateMulAdd2() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorNegateMulAdd2");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorNegateMulAdd2();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorNegateMulAdd2()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_vectorNegateMulSub() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("vectorNegateMulSub");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = vectorNegateMulSub();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, vectorNegateMulSub()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_reductionAdd() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("reductionAdd");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = reductionAdd();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, reductionAdd()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_reductionMax() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("reductionMax");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = reductionMax();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, reductionMax()));
    }

    @org.junit.jupiter.api.Test
    @org.junit.jupiter.api.Timeout(60)
    void verify_reductionMin() throws Exception {
        var wb = jdk.test.whitebox.WhiteBox.getWhiteBox();
        var method = getClass().getDeclaredMethod("reductionMin");
        Object interpreted;
        wb.setBooleanVMFlag("UseCompiler", false);
        try {
            interpreted = reductionMin();
        } finally {
            wb.setBooleanVMFlag("UseCompiler", true);
        }
        org.junit.jupiter.api.Assertions.assertEquals(0, wb.getMethodCompilationLevel(method));
        org.junit.jupiter.api.Assertions.assertTrue(wb.enqueueMethodForCompilation(method, 4));
        while (wb.getMethodCompilationLevel(method) != 4) Thread.sleep(10);
        org.junit.jupiter.api.Assertions.assertTrue(java.util.Objects.deepEquals(interpreted, reductionMin()));
    }
}
