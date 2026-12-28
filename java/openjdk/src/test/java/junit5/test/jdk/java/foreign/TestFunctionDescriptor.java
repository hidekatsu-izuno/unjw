/*
 * Copyright (c) 2020, 2023, Oracle and/or its affiliates. All rights reserved.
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
 * @run testng/othervm --enable-native-access=ALL-UNNAMED TestFunctionDescriptor
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodType;
import java.util.List;
import java.util.Optional;



public class TestFunctionDescriptor extends NativeTestHelper {

    static final String DUMMY_ATTR = "dummy";

    @org.junit.jupiter.api.Test
    public void testOf() {
        FunctionDescriptor fd = FunctionDescriptor.of(C_INT, C_DOUBLE, C_LONG_LONG);

        ValueAssertions.assertValueEquals(fd.argumentLayouts(), List.of(C_DOUBLE, C_LONG_LONG));
        Optional<MemoryLayout> returnLayoutOp = fd.returnLayout();
        Assertions.assertTrue(returnLayoutOp.isPresent());
        ValueAssertions.assertValueEquals(returnLayoutOp.get(), C_INT);
    }

    @org.junit.jupiter.api.Test
    public void testOfVoid() {
        FunctionDescriptor fd = FunctionDescriptor.ofVoid(C_DOUBLE, C_LONG_LONG);

        ValueAssertions.assertValueEquals(fd.argumentLayouts(), List.of(C_DOUBLE, C_LONG_LONG));
        Optional<MemoryLayout> returnLayoutOp = fd.returnLayout();
        Assertions.assertFalse(returnLayoutOp.isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testAppendArgumentLayouts() {
        FunctionDescriptor fd = FunctionDescriptor.of(C_INT, C_DOUBLE, C_LONG_LONG);
        fd = fd.appendArgumentLayouts(C_POINTER);

        ValueAssertions.assertValueEquals(fd.argumentLayouts(), List.of(C_DOUBLE, C_LONG_LONG, C_POINTER));
        Optional<MemoryLayout> returnLayoutOp = fd.returnLayout();
        Assertions.assertTrue(returnLayoutOp.isPresent());
        ValueAssertions.assertValueEquals(returnLayoutOp.get(), C_INT);
    }

    @org.junit.jupiter.api.Test
    public void testChangeReturnLayout() {
        FunctionDescriptor fd = FunctionDescriptor.of(C_INT, C_DOUBLE, C_LONG_LONG);
        fd = fd.changeReturnLayout(C_INT);

        ValueAssertions.assertValueEquals(fd.argumentLayouts(), List.of(C_DOUBLE, C_LONG_LONG));
        Optional<MemoryLayout> returnLayoutOp = fd.returnLayout();
        Assertions.assertTrue(returnLayoutOp.isPresent());
        ValueAssertions.assertValueEquals(returnLayoutOp.get(), C_INT);
    }

    @org.junit.jupiter.api.Test
    public void testDropReturnLayout() {
        FunctionDescriptor fd = FunctionDescriptor.of(C_INT, C_DOUBLE, C_LONG_LONG);
        fd = fd.dropReturnLayout();

        ValueAssertions.assertValueEquals(fd.argumentLayouts(), List.of(C_DOUBLE, C_LONG_LONG));
        Optional<MemoryLayout> returnLayoutOp = fd.returnLayout();
        Assertions.assertFalse(returnLayoutOp.isPresent());
    }

    @org.junit.jupiter.api.Test
    public void testEquals() {
        FunctionDescriptor fd = FunctionDescriptor.of(C_INT, C_INT, C_INT);
        ValueAssertions.assertValueEquals(fd, fd);
        FunctionDescriptor fdReturnSomethingElse = FunctionDescriptor.of(C_LONG_LONG, C_INT, C_INT);
        FunctionDescriptor fdOtherArguments = FunctionDescriptor.of(C_INT, C_INT);
        Assertions.assertFalse(fd.equals(fdReturnSomethingElse));
        Assertions.assertFalse(fd.equals(fdOtherArguments));
        Assertions.assertFalse(fd.equals(null));
        Assertions.assertFalse(fd.equals("A"));
    }

    @org.junit.jupiter.api.Test
    public void testCarrierMethodType() {
        FunctionDescriptor fd = FunctionDescriptor.of(C_INT,
                C_INT,
                MemoryLayout.structLayout(C_INT, C_INT),
                MemoryLayout.sequenceLayout(3, C_INT));
        MethodType cmt = fd.toMethodType();
        ValueAssertions.assertValueEquals(cmt, MethodType.methodType(int.class, int.class, MemorySegment.class, MemorySegment.class));
    }

    @org.junit.jupiter.api.Test
    public void testBadCarrierMethodType() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor fd = FunctionDescriptor.of(C_INT,
                    C_INT,
                    MemoryLayout.structLayout(C_INT, C_INT),
                    MemoryLayout.sequenceLayout(3, C_INT),
                    MemoryLayout.paddingLayout(4));
            fd.toMethodType(); // should throw
        });
    }

    @org.junit.jupiter.api.Test
    public void testIllegalInsertArgNegIndex() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor fd = FunctionDescriptor.of(C_INT);
            fd.insertArgumentLayouts(-1, C_INT);
        });
    }

    @org.junit.jupiter.api.Test
    public void testIllegalInsertArgOutOfBounds() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor fd = FunctionDescriptor.of(C_INT);
            fd.insertArgumentLayouts(2, C_INT);
        });
    }

    @org.junit.jupiter.api.Test
    public void testBadPaddingInVoidFunction() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor.ofVoid(MemoryLayout.paddingLayout(1));
        });
    }

    @org.junit.jupiter.api.Test
    public void testBadPaddingInNonVoidFunction() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor.of(MemoryLayout.paddingLayout(1));
        });
    }

    @org.junit.jupiter.api.Test
    public void testBadPaddingInAppendArgLayouts() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor.ofVoid().appendArgumentLayouts(MemoryLayout.paddingLayout(1));
        });
    }

    @org.junit.jupiter.api.Test
    public void testBadPaddingInInsertArgLayouts() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor.ofVoid().insertArgumentLayouts(0, MemoryLayout.paddingLayout(1));
        });
    }

    @org.junit.jupiter.api.Test
    public void testBadPaddingInChangeRetLayout() {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            FunctionDescriptor.ofVoid().changeReturnLayout(MemoryLayout.paddingLayout(1));
        });
    }

}
