// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6369605/T6369605b.java
class Compile3900fe2258ceTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6369605");
        fixture("T6369605b.java",
                "/*\n * Copyright (c) 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6369605b {\n    static <T extends List<X>, X> List<T> m1() {\n        return null;\n    }\n\n    static <T extends List<U>, U extends List<X>, X> List<T> m2() {\n        return null;\n    }\n\n    static <T extends List<U>, U extends List<V>, V extends List<X>, X> List<T> m3() {\n        return null;\n    }\n\n    List<?> l1 = m1();\n    List<?> l2 = m2();\n    List<?> l3 = m3();\n}\n");
        checkCompile(false, null, "T6369605b.java");
    }
}
