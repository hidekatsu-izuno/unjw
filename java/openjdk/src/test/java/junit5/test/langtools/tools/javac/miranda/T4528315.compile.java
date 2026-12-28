// OpenJDK 25 compiler fixture: test/langtools/tools/javac/miranda/T4528315.java
class Compile3d2f39ed6c8fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/miranda");
        fixture("T4528315.java",
                "/*\n * Copyright (c) 2002, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\nclass E1 extends Exception {}\nclass E2 extends Exception {}\nclass E3 extends Exception {}\nclass E4 extends E1 {}\ninterface I1 {\n    void foo() throws E1, E2;\n}\ninterface I2 {\n    void foo() throws E3, E4;\n}\ninterface I3 extends I1, I2 {\n    // void foo() throws E4;\n}\nclass Blah {\n    public void foo(I3 i3) {\n        try {\n            i3.foo();\n        } catch (E4 e4) {\n        }\n    }\n}\n");
        checkCompile(false, null, "T4528315.java");
    }
}
