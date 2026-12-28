// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8156954/T8156954.java
class Compile7b57653511e6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8156954");
        fixture("T8156954.java",
                "/*\n * Copyright (c) 2016, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\nimport java.util.function.Function;\n\nclass T8156954 {\n\n    <T, R> void m1(Function<R, T> f1, Function<T, R> f2, R r) { }\n    <T, R> void m2(Function<T, R> f1, Function<R, T> f2, R r) { }\n\n    void m(Integer intValue) {\n        m1(o -> o, o -> o , intValue);\n        m2(o -> o, o -> o , intValue);\n    }\n}\n");
        checkCompile(false, null, "T8156954.java");
    }
}
