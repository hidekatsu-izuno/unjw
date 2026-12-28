// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6270087/T6270087.java
class Compile96aa9898163eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6270087");
        fixture("T6270087.java",
                "/*\n * Copyright (c) 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\nclass T6270087 {\n\n    static class Foo<X> {}\n\n    <S extends Comparable<S>> void test1(Comparable<Integer> c) {\n        Object o = (Comparable<S>)c;\n    }\n\n   <U extends Throwable, V extends Runnable> void test2(Foo<V> lv) {\n        Object o = (Foo<U>) lv;\n   }\n}\n");
        checkCompile(false, null, "T6270087.java");
    }
}
