// OpenJDK 25 compiler fixture: test/langtools/tools/javac/CastInterface2Array.java
class Compile9f99b1357c7dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("CastInterface2Array.java",
                "/*\n * Copyright (c) 1999, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\npublic class CastInterface2Array {\n\n    java.io.Serializable s;\n\n    int[] k;\n\n    void foo() {\n        k = (int[])s;\n    }\n\n    // A similar case to verify that\n    // array classes implement java.io.Serializable\n\n    byte[] array = null;\n    java.io.Serializable c = array;\n}\n");
        checkCompile(false, null, "CastInterface2Array.java");
    }
}
