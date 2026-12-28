// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/6738538/T6738538b.java
class Compile062f40cc0649Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks/6738538");
        fixture("T6738538b.java",
                "/*\n * Copyright (c) 2008, 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\nclass T6738538b {\n    interface I1 {\n        Object m();\n    }\n\n    interface I2 {}\n\n    class C1<T> implements I1 {\n        public T m() {\n            return null;\n        }\n    }\n\n    class C2<T extends C1<?> & I2> {}\n}\n");
        checkCompile(false, null, "T6738538b.java");
    }
}
