// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/inaccessibleMref01/InaccessibleMref01.java
class Compilea62bfdaa0253Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/inaccessibleMref01");
        fixture("InaccessibleMref01.out",
                "InaccessibleMref01.java:14:17: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.not.def.public.cant.access: m(), p1.C))\n1 error\n");
        fixture("InaccessibleMref01.java",
                "\n\n\n\n\n\n\nclass InaccessibleMref01 {\n    interface SAM {\n        void m();\n    }\n\n    void test(p1.C c) {\n        SAM s = c::m;\n    }\n}\n");
        fixture("p1/C.java", "/*\n * Copyright (c) 2013, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage p1;\n\npublic class C {\n    void m() { }\n}\n");
        checkCompile(true, "InaccessibleMref01.out", "-XDrawDiagnostics", "InaccessibleMref01.java");
    }
}
