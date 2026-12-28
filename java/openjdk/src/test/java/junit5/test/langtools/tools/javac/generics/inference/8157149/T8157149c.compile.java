// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8157149/T8157149c.java
class Compile5ea00a871b06Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8157149");
        fixture("T8157149c.java",
                "/*\n * Copyright (c) 2016, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\nclass T8157149c  {\n\n    interface I<T extends C<?, ?>, U> {\n        T m(U o);\n    }\n\n    static class C<T, U> {\n        C(T f) { }\n    }\n\n    <T, A> void m(I<C<T, Object>, A> o1, A o2) { }\n\n    void test(Object o) {\n        m(C::new, o);\n    }\n}\n");
        checkCompile(false, null, "T8157149c.java");
    }
}
