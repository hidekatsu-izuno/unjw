// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/LowerBoundGLB.java
class Compile8779d4996dfdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("LowerBoundGLB.java",
                "/*\n * Copyright (c) 2014, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\npublic class LowerBoundGLB {\n\n    interface Box<T> {\n        T get();\n        void set(T arg);\n    }\n\n    <T> T doGLB(Box<? super T> b1, Box<? super T> b2) {\n        return null;\n    }\n\n    void test(Box<? super String> l1, Box<? super CharSequence> l2) {\n        doGLB(l1, l2).substring(3);\n    }\n\n}\n");
        checkCompile(false, null, "LowerBoundGLB.java");
    }
}
