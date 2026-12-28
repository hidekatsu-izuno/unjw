/*
 * Copyright (c) 2015, 2019, Oracle and/or its affiliates. All rights reserved.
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

/**
 * @test
 * @library /
 * @requires vm.jvmci
 * @modules jdk.internal.vm.ci/jdk.vm.ci.hotspot
 *          jdk.internal.vm.ci/jdk.vm.ci.code
 *          jdk.internal.vm.ci/jdk.vm.ci.code.site
 *          jdk.internal.vm.ci/jdk.vm.ci.meta
 *          jdk.internal.vm.ci/jdk.vm.ci.runtime
 *          jdk.internal.vm.ci/jdk.vm.ci.common
 * @run junit/othervm -da:jdk.vm.ci... -XX:+UnlockExperimentalVMOptions -XX:+EnableJVMCI
 *                   -XX:-UseJVMCICompiler compiler.jvmci.errors.TestInvalidCompilationResult
 */

package compiler.jvmci.errors;

import compiler.jvmci.common.CodeInstallerTest;
import jdk.vm.ci.code.StackSlot;
import jdk.vm.ci.code.site.ConstantReference;
import jdk.vm.ci.code.site.DataPatch;
import jdk.vm.ci.code.site.DataSectionReference;
import jdk.vm.ci.code.site.Infopoint;
import jdk.vm.ci.code.site.InfopointReason;
import jdk.vm.ci.code.site.Mark;
import jdk.vm.ci.code.site.Reference;
import jdk.vm.ci.code.site.Site;
import jdk.vm.ci.common.JVMCIError;
import jdk.vm.ci.hotspot.HotSpotCompiledCode.Comment;
import jdk.vm.ci.hotspot.HotSpotConstant;
import jdk.vm.ci.meta.Assumptions.Assumption;
import jdk.vm.ci.meta.VMConstant;


/**
 * Tests for errors in the code installer.
 */
public class TestInvalidCompilationResult extends CodeInstallerTest {

    private static class InvalidAssumption extends Assumption {
    }

    private static class InvalidVMConstant implements VMConstant {

        public boolean isDefaultForKind() {
            return false;
        }

        public String toValueString() {
            return null;
        }
    }

    private static class InvalidReference extends Reference {

        @Override
        public int hashCode() {
            return 0;
        }

        @Override
        public boolean equals(Object obj) {
            return false;
        }
    }

    // DataSectionAlignment value matches the alignment sizeof(jdouble) of the CodeBuffer::SECT_CONSTS code section
    static final int validDataSectionAlignment = 8;

    @org.junit.jupiter.api.Test
    public void testInvalidAssumption() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            installEmptyCode(new Site[0], new Assumption[]{new InvalidAssumption()}, new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidAlignment() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], 7, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullDataPatchInDataSection() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[]{null}, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullReferenceInDataSection() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[]{new DataPatch(0, null)}, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidDataSectionReference() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            DataSectionReference ref = new DataSectionReference();
            ref.setOffset(0);
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[]{new DataPatch(0, ref)}, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidNarrowMethodInDataSection() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            HotSpotConstant c = (HotSpotConstant) dummyMethod.getEncoding();
            ConstantReference ref = new ConstantReference((VMConstant) c.compress());
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[]{new DataPatch(0, ref)}, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullConstantInDataSection() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            ConstantReference ref = new ConstantReference(null);
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[]{new DataPatch(0, ref)}, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidConstantInDataSection() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            ConstantReference ref = new ConstantReference(new InvalidVMConstant());
            installEmptyCode(new Site[0], new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[]{new DataPatch(0, ref)}, null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullReferenceInCode() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            installEmptyCode(new Site[]{new DataPatch(0, null)}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullConstantInCode() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            ConstantReference ref = new ConstantReference(null);
            installEmptyCode(new Site[]{new DataPatch(0, ref)}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidConstantInCode() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            ConstantReference ref = new ConstantReference(new InvalidVMConstant());
            installEmptyCode(new Site[]{new DataPatch(0, ref)}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidReference() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            InvalidReference ref = new InvalidReference();
            installEmptyCode(new Site[]{new DataPatch(0, ref)}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testOutOfBoundsDataSectionReference() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            DataSectionReference ref = new DataSectionReference();
            ref.setOffset(0x1000);
            installEmptyCode(new Site[]{new DataPatch(0, ref)}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidMark() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            installEmptyCode(new Site[]{new Mark(0, new Object())}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidMarkInt() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            installEmptyCode(new Site[]{new Mark(0, -1)}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testNullSite() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> {
            installEmptyCode(new Site[]{null}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInfopointMissingDebugInfo() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            Infopoint info = new Infopoint(0, null, InfopointReason.METHOD_START);
            installEmptyCode(new Site[]{info}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], null);
        });
    }

    @org.junit.jupiter.api.Test
    public void testSafepointMissingDebugInfo() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            Infopoint info = new Infopoint(0, null, InfopointReason.SAFEPOINT);
            StackSlot deoptRescueSlot = StackSlot.get(null, 0, true);
            installEmptyCode(new Site[]{info}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], deoptRescueSlot);
        });
    }

    @org.junit.jupiter.api.Test
    public void testInvalidDeoptRescueSlot() {
        org.junit.jupiter.api.Assertions.assertThrows(JVMCIError.class, () -> {
            StackSlot deoptRescueSlot = StackSlot.get(null, -1, false);
            installEmptyCode(new Site[]{}, new Assumption[0], new Comment[0], validDataSectionAlignment, new DataPatch[0], deoptRescueSlot);
        });
    }
}
