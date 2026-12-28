// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/7003744/T7003744b.java
class Compile6004b6dfde5aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment/7003744");
        fixture("T7003744b.java",
                "/*\n * Copyright (c) 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\nclass T7003744b {\n    void test() {\n        final int bogus;\n\n        for (int i1 = 0, i2 = 2; i1 < i2; i1++) {\n         final int i_1 = 2;\n        }\n        for (Object o : new Object[] { null }) {\n         final int i_2 = 2;\n        }\n\n        bogus = 4;\n    }\n}\n");
        checkCompile(false, null, "T7003744b.java");
    }
}
