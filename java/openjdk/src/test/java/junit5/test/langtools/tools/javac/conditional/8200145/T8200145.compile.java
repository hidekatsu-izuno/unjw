// OpenJDK 25 compiler fixture: test/langtools/tools/javac/conditional/8200145/T8200145.java
class Compile72fdcae09363Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/conditional/8200145");
        fixture("T8200145.java",
                "/*\n * Copyright (c) 2021, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\npublic class T8200145 {\n    static class Outer {\n        class Inner<T> implements Runnable { public void run() {} }\n    }\n\n    void test(Outer outer) {\n        boolean test =  1 == 1 ;\n        Outer.Inner<String> inner1 = outer.new Inner<>();\n        Outer.Inner<String> inner2 = test ? outer.new Inner<>() : null;\n        Outer.Inner<String> inner3 = test ? null: outer.new Inner<>();\n        Outer.Inner<String> inner4 = test ? outer.new Inner<>() : outer.new Inner<>();\n    }\n}\n");
        checkCompile(false, null, "T8200145.java");
    }
}
