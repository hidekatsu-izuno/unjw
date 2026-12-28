// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8176714/TimingOfMReferenceCheckingTest02.java
class Compilee5b8f1add951Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8176714");
        fixture("TimingOfMReferenceCheckingTest02.java",
                "/*\n * Copyright (c) 2017, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\nimport java.util.function.*;\n\npublic class TimingOfMReferenceCheckingTest02 {\n    <Z> void g(Consumer<Z> fzr, Z z) {}\n   <T> T f(T t) { return null; }\n\n   void test(boolean cond) {\n        g(cond ?\n            f(cond ?\n                this::m :\n                this::m) :\n            this::m, \"\");\n    }\n\n    void m(String s) {}\n    void m(Integer i) {}\n}\n");
        checkCompile(false, null, "TimingOfMReferenceCheckingTest02.java");
    }
}
