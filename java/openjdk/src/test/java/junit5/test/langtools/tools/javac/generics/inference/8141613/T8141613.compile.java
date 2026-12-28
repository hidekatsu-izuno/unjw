// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8141613/T8141613.java
class Compilef7bd18251ff2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8141613");
        fixture("T8141613.java",
                "/*\n * Copyright (c) 2015, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\nclass T8141613 {\n\n    static class Sub<V, L> implements Sup<V, L> {\n        Sub(Bar<V> barv) { }\n    }\n\n    interface Bar<V> { }\n\n    interface Sup<V, L> { }\n\n    <L> void test() {\n        Sup<?, L> res1 = makeSub(makeBar());\n        Sup<?, L> res2 = new Sub<>(makeBar());\n    }\n\n    <S, U> Sub<S, U> makeSub(Bar<S> bars) { return null; }\n\n    <B> Bar<?> makeBar() {\n        return null;\n    }\n}\n");
        checkCompile(false, null, "T8141613.java");
    }
}
