// OpenJDK 25 compiler fixture: test/langtools/tools/javac/AccessMethods/LateAddition.java
class Compiled11f9568f7cdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/AccessMethods");
        fixture("LateAddition.java",
                "/*\n * Copyright (c) 1998, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n/*\n * This is the example submitted in the bug report.\n * It should compile successfully.\n * Future changes to the compiler may affect the timing\n * of the creation of access methods, making it an unreliable\n * test of the condition described in the summary.\n */\n\npublic class LateAddition {\n    public int f() {\n        class Local {\n            private int i = 5;\n        }\n        return (new Local()).i;\n    }\n}\n");
        checkCompile(false, null, "LateAddition.java");
    }
}
