// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InstanceInitException_2.java
class Compileff8a118c649cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InstanceInitException_2.java",
                "/*\n * Copyright (c) 2000, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\npublic class InstanceInitException_2 {\n\n    int x = 1;\n\n    class Exn1 extends Exception {}\n    class Exn2 extends Exception {}\n\n    class Inner {\n\n        Inner() throws Exn1 {}\n\n        Inner(int x) throws Exn1, Exn2 {}\n\n        {\n            if (x > 0) throw new Exn1();\n            if (x > 0) throw new Exn2();  // error -- not declared in Inner()\n        }\n\n    }\n\n}\n");
        checkCompile(true, null, "InstanceInitException_2.java");
    }
}
