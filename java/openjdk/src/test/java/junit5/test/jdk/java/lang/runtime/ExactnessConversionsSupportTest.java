/*
 * Copyright (c) 2024, Oracle and/or its affiliates. All rights reserved.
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



import java.io.Serializable;
import java.lang.Enum.EnumDesc;
import java.lang.classfile.ClassFile;
import java.lang.constant.ClassDesc;
import java.lang.constant.ConstantDescs;
import java.lang.constant.MethodTypeDesc;
import java.lang.invoke.CallSite;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.lang.reflect.AccessFlag;
import java.lang.runtime.ExactConversionsSupport;
import java.lang.runtime.SwitchBootstraps;
import java.util.concurrent.atomic.AtomicBoolean;

import static org.junit.jupiter.api.Assertions.*;

/**
 * @test
 * @bug 8304487
 * @summary Verify boundary and special cases of exact conversion predicates
 * @compile ExactnessConversionsSupportTest.java
 * @run testng/othervm ExactnessConversionsSupportTest
 */

public class ExactnessConversionsSupportTest {

    @org.junit.jupiter.api.Test
    public  void main(String[] args) {
        testByte();
        testShort();
        testChar();
        testInt();
        testLong();
        testFloat();
        testDouble();
    }

    @org.junit.jupiter.api.Test
    public  void testByte() {
        assertEquals(ExactConversionsSupport.isIntToByteExact((byte) (Byte.MAX_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToByteExact((byte) (0)),  true);
        assertEquals(ExactConversionsSupport.isIntToByteExact((byte) (Byte.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToByteExact((short) (Short.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToByteExact((short) (0)),  true);
        assertEquals(ExactConversionsSupport.isIntToByteExact((short) (Short.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToByteExact((char) (Character.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToByteExact((char) (Character.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToByteExact(Integer.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isIntToByteExact(0),  true);
        assertEquals(ExactConversionsSupport.isIntToByteExact(Integer.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isLongToByteExact(Long.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isLongToByteExact(0L),  true);
        assertEquals(ExactConversionsSupport.isLongToByteExact(Long.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(Float.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact((float) 0),  true);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(Float.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(Float.NaN), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(Float.POSITIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(Float.NEGATIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(-0.0f), false);
        assertEquals(ExactConversionsSupport.isFloatToByteExact(+0.0f),  true);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(Double.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(0d),  true);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(Double.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(Double.NaN), false);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(Double.POSITIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(Double.NEGATIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(-0.0d), false);
        assertEquals(ExactConversionsSupport.isDoubleToByteExact(+0.0d),  true);
    }
    @org.junit.jupiter.api.Test
    public  void testShort() {
        assertEquals(ExactConversionsSupport.isIntToShortExact((byte) (Byte.MAX_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((byte) (0)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((byte) (Byte.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((short) (Short.MAX_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((short) (0)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((short) (Short.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((char) (Character.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToShortExact((char) (Character.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((Integer.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToShortExact((0)),  true);
        assertEquals(ExactConversionsSupport.isIntToShortExact((Integer.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isLongToShortExact(Long.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isLongToShortExact(0L),  true);
        assertEquals(ExactConversionsSupport.isLongToShortExact(Long.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(Float.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(0f),  true);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(Float.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(Float.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(Float.NaN), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(Float.POSITIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(Float.NEGATIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(-0.0f), false);
        assertEquals(ExactConversionsSupport.isFloatToShortExact(+0.0f),  true);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(Double.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact((double) 0),  true);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(Double.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(Double.NaN), false);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(Double.POSITIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(Double.NEGATIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(-0.0d), false);
        assertEquals(ExactConversionsSupport.isDoubleToShortExact(+0.0d),  true);
    }
    @org.junit.jupiter.api.Test
    public  void testChar() {
        assertEquals(ExactConversionsSupport.isIntToCharExact((byte) (Byte.MAX_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact((byte) (0)),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact((byte) (Byte.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToCharExact((short) (Short.MAX_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact((short) (0)),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact((short) (Short.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToCharExact((char) (Character.MAX_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact((char) (Character.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact (Integer.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isIntToCharExact(0),  true);
        assertEquals(ExactConversionsSupport.isIntToCharExact(Integer.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isLongToCharExact(Long.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isLongToCharExact(0l),  true);
        assertEquals(ExactConversionsSupport.isLongToCharExact(Long.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(Float.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact((float) 0),  true);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(Float.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(Float.NaN), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(Float.POSITIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(Float.NEGATIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(-0.0f), false);
        assertEquals(ExactConversionsSupport.isFloatToCharExact(+0.0f),  true);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(Double.MAX_VALUE), false);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact((double) 0),  true);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(Double.MIN_VALUE), false);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(Double.NaN), false);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(Double.POSITIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(Double.NEGATIVE_INFINITY), false);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(-0.0d), false);
        assertEquals(ExactConversionsSupport.isDoubleToCharExact(+0.0d),  true);
    }
    @org.junit.jupiter.api.Test
    public  void testInt() {
        assertEquals(ExactConversionsSupport.isLongToIntExact((Long.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isLongToIntExact((0L)),  true);
        assertEquals(ExactConversionsSupport.isLongToIntExact((Long.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((Float.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact(((float) 0)),  true);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((Float.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((Float.NaN)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((Float.POSITIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((Float.NEGATIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((-0.0f)), false);
        assertEquals(ExactConversionsSupport.isFloatToIntExact((+0.0f)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((Double.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact(((double) 0)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((Double.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((Double.NaN)), false);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((Double.POSITIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((Double.NEGATIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((-0.0d)), false);
        assertEquals(ExactConversionsSupport.isDoubleToIntExact((+0.0d)),  true);
    }
    @org.junit.jupiter.api.Test
    public  void testLong() {
        assertEquals(ExactConversionsSupport.isFloatToLongExact((Float.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isFloatToLongExact(((float) 0)),  true);
        assertEquals(ExactConversionsSupport.isFloatToLongExact((Float.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isFloatToLongExact((Float.NaN)), false);
        assertEquals(ExactConversionsSupport.isFloatToLongExact((Float.POSITIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isFloatToLongExact((Float.NEGATIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isFloatToLongExact((-0.0f)), false);
        assertEquals(ExactConversionsSupport.isFloatToLongExact((+0.0f)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((Double.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact(((double) 0)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((Double.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((Double.NaN)), false);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((Double.POSITIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((Double.NEGATIVE_INFINITY)), false);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((-0.0d)), false);
        assertEquals(ExactConversionsSupport.isDoubleToLongExact((+0.0d)),  true);
    }
    @org.junit.jupiter.api.Test
    public  void testFloat() {
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((byte) (Byte.MAX_VALUE))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((byte) (0))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((byte) (Byte.MIN_VALUE))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((short) (Short.MAX_VALUE))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((short) (0))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((short) (Short.MIN_VALUE))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((char) (Character.MAX_VALUE))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact(((char) (Character.MIN_VALUE))),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact( (Integer.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isIntToFloatExact((0)),  true);
        assertEquals(ExactConversionsSupport.isIntToFloatExact((Integer.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isLongToFloatExact((Long.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isLongToFloatExact((0l)),  true);
        assertEquals(ExactConversionsSupport.isLongToFloatExact((Long.MIN_VALUE)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((Double.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact(((double) 0)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((Double.MIN_VALUE)), false);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((Double.NaN)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((Double.POSITIVE_INFINITY)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((Double.NEGATIVE_INFINITY)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((-0.0d)),  true);
        assertEquals(ExactConversionsSupport.isDoubleToFloatExact((+0.0d)),  true);
    }
    @org.junit.jupiter.api.Test
    public  void testDouble() {
        assertEquals(ExactConversionsSupport.isLongToDoubleExact((Long.MAX_VALUE)), false);
        assertEquals(ExactConversionsSupport.isLongToDoubleExact((0L)),  true);
        assertEquals(ExactConversionsSupport.isLongToDoubleExact((Long.MIN_VALUE)),  true);
    }

    static void assertEquals(boolean expected, boolean actual) {
        if (expected != actual) {
            throw new AssertionError("Expected: " + expected + ", actual: " + actual);
        }
    }
}
