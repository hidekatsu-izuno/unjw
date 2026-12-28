// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ThrowsIntersection_3.java
class Compile3ab565b3123aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ThrowsIntersection_3.java",
                "/*\n * Copyright (c) 2000, 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\npackage ThrowsIntersection_3;\n\nclass Ex1 extends Exception {}\nclass Ex2 extends Exception {}\n\ninterface a {\n  int m1() throws Ex1;\n}\n\ninterface b {\n  int m1() throws Ex2;\n}\n\n// Should fail regardless of order in which superinterfaces appear.\n//abstract class c implements a, b {}\nabstract class c implements b, a {}\n\nclass d extends c  {\n  public int m1() throws Ex1 {\n    return 1;\n  }\n}\n");
        checkCompile(true, null, "ThrowsIntersection_3.java");
    }
}
