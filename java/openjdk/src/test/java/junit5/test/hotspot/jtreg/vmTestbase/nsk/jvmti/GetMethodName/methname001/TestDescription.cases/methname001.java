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

package nsk.jvmti.GetMethodName;

import java.io.PrintStream;

public class methname001 {

    final static int JCK_STATUS_BASE = 95;

    static {
        try {
            System.loadLibrary("methname001");
        } catch (UnsatisfiedLinkError ule) {
            System.err.println("Could not load methname001 library");
            System.err.println("java.library.path:"
                + System.getProperty("java.library.path"));
            throw ule;
        }
    }

    native static int check();

    @org.junit.jupiter.api.DisplayName("main/othervm/native -agentlib:methname001 nsk.jvmti.GetMethodName.methname001")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {};
        args = nsk.share.jvmti.JVMTITest.commonInit(args);

        // produce JCK-like exit status.
        { org.junit.jupiter.api.Assertions.assertEquals(JCK_STATUS_BASE, run(args, System.out) + JCK_STATUS_BASE); return; }
    }

    public static int run(String argv[], PrintStream ref) {
        return check();
    }

    static float[] meth_stat(int i, String s) {
        return new float[i];
    }

    char meth_1(char c1) {
        return c1;
    }

    char meth_1(char c1, char c2) {
        return c2;
    }

    class Inn {
        String fld;
        void meth_inn(String s) {
            fld = s;
        }
    }
}

class methname001a {
    public methname001 meth_new() {
        return new methname001();
    }
}
