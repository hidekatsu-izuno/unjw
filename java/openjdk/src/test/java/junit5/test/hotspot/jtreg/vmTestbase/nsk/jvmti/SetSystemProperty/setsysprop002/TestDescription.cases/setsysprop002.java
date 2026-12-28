/*
 * Copyright (c) 2003, 2018, Oracle and/or its affiliates. All rights reserved.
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

package nsk.jvmti.SetSystemProperty;

import java.io.PrintStream;

import nsk.share.*;
import nsk.share.jvmti.*;

public class setsysprop002 extends DebugeeClass {

    /** Load native library if required. */
    static {
        loadLibrary("setsysprop002");
    }

    /** Run test from command line. */
    @org.junit.jupiter.api.DisplayName("main/othervm/native -agentlib:setsysprop002=-waittime=5 -Dnsk.jvmti.test.property=initial_value_of_nsk.jvmti.test.property -Dnsk.jvmti.test.property.empty.old= -Dnsk.jvmti.test.property.empty.new=initial_value_of_nsk.jvmti.test.property.empty.new nsk.jvmti.SetSystemProperty.setsysprop002")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] argv = {};
        argv = nsk.share.jvmti.JVMTITest.commonInit(argv);

        // JCK-compatible exit
        { org.junit.jupiter.api.Assertions.assertEquals(Consts.JCK_STATUS_BASE, run(argv, System.out) + Consts.JCK_STATUS_BASE); return; }
    }

    /** Run test from JCK-compatible environment. */
    public static int run(String argv[], PrintStream out) {
        return new setsysprop002().runIt(argv, out);
    }

    /* =================================================================== */

    /* scaffold objects */
    ArgumentHandler argHandler = null;
    Log log = null;
    int status = Consts.TEST_PASSED;

    /** Run debuggee code. */
    public int runIt(String argv[], PrintStream out) {
        argHandler = new ArgumentHandler(argv);
        log = new Log(out, argHandler);

        // testing sync
        log.display("Sync: debugee ready");
        status = checkStatus(status);

        return status;
    }
}
