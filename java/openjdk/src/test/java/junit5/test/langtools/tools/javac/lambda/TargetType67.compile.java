// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType67.java
class Compile8a7ced882cc9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType67.java",
                "/*\n * Copyright (c) 2013, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\nclass TargetType67 {\n\n    interface Func<A, B> {\n        B f(A a);\n    }\n\n    class List<X> {\n\n        <M> List<M> map(Func<X, M> f) {\n            return null;\n        }\n\n        <A> List<A> apply(final List<Func<X, A>> lf) {\n            return null;\n        }\n\n        <B, C> List<C> bind(final List<B> lb, final Func<X, Func<B, C>> f) {\n            return lb.apply(map(f));\n        }\n    }\n}\n");
        checkCompile(false, null, "TargetType67.java");
    }
}
