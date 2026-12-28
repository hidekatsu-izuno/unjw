// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperNew3.java
class Compilecdf5d09fb2a9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("SuperNew3.java",
                "/*\n * Copyright (c) 2002, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\npublic class SuperNew3 {\n    SuperNew3() {}\n    SuperNew3(Object o) {}\n    void foo() {\n        class One extends SuperNew3 {}\n        class Two extends SuperNew3 {\n            Two() {\n                super(new One() {\n                        { new One(); }\n                    });\n            }\n        }\n    }\n}\n");
        checkCompile(false, null, "SuperNew3.java");
    }
}
