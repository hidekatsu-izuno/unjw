// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6650759/T6650759a.java
class Compiledc6524b28a98Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6650759");
        fixture("T6650759a.java",
                "/*\n * Copyright (c) 2009, 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\nclass T6650759a {\n\n    public static interface Interface<T> { }\n    public static class IntegerInterface implements Interface<Integer> { }\n\n    <I extends Interface<T>, T> T getGenericValue(I test) { return null; }\n\n    void testSet(Integer test) { }\n\n    void test() {\n        Integer test = getGenericValue(new IntegerInterface());\n        testSet(getGenericValue(new IntegerInterface()));\n    }\n}\n");
        checkCompile(false, null, "T6650759a.java");
    }
}
