/*
 * Copyright (c) 2020, 2024, Oracle and/or its affiliates. All rights reserved.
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
package nsk.share.jdi;

import com.sun.jdi.ReferenceType;
import nsk.share.Consts;
import nsk.share.TestBug;

import java.io.PrintStream;

/*
 * Subclass of ClassExclusionFilterTest, create ClassReferenceFilter instead
 * of ClassExclusionFilter, this filter is added by request's method
 * addClassFilter(ReferenceType referenceType)
 */
public class ClassFilterTest_ReferenceType extends ClassExclusionFilterTest {
    @org.junit.jupiter.api.DisplayName("main/othervm/native nsk.share.jdi.ClassFilterTest_ReferenceType -verbose -arch=${os.family}-${os.simpleArch} -waittime=5 -debugee.vmkind=java -transport.address=dynamic -debugee.vmkeys=${test.vm.opts} ${test.java.opts} -allowMissedEvents MONITOR_CONTENTED_ENTERED -eventType MONITOR_CONTENTED_ENTERED -debuggeeClassName nsk.share.jdi.MonitorEventsDebuggee -classPatterns nsk.share.jdi.MonitorEnterExecutor_1Subclass:nsk.share.jdi.MonitorEnterExecutor_2Subclass")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] argv = {"-verbose", "-arch=${os.family}-${os.simpleArch}", "-waittime=5", "-debugee.vmkind=java", "-transport.address=dynamic", "-debugee.vmkeys=${test.vm.opts} ${test.java.opts}", "-allowMissedEvents", "MONITOR_CONTENTED_ENTERED", "-eventType", "MONITOR_CONTENTED_ENTERED", "-debuggeeClassName", "nsk.share.jdi.MonitorEventsDebuggee", "-classPatterns", "nsk.share.jdi.MonitorEnterExecutor_1Subclass:nsk.share.jdi.MonitorEnterExecutor_2Subclass"};
        int result = run(argv,System.out);
        if (result != 0) {
            throw new RuntimeException("TEST FAILED with result " + result);
        }
    }

    public static int run(String[] argv, PrintStream out) {
        return new ClassFilterTest_ReferenceType().runIt(argv, out);
    }

    protected int getTestFiltersNumber() {
        return classPatterns.length;
    }

    protected EventFilters.DebugEventFilter[] createTestFilters(int testedFilterIndex) {
        if (testedFilterIndex < 0 || testedFilterIndex >= classPatterns.length) {
            throw new TestBug("Invalid testedFilterIndex: " + testedFilterIndex);
        }

        ReferenceType referenceType = debuggee.classByName(classPatterns[testedFilterIndex]);
        if (referenceType == null) {
            throw new TestBug("Invalid class name is passed: " + classPatterns[testedFilterIndex]);
        }

        return new EventFilters.DebugEventFilter[]{new EventFilters.ClassReferenceFilter(referenceType)};
    }
}
