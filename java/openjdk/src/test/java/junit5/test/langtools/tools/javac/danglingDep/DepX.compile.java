// OpenJDK 25 compiler fixture: test/langtools/tools/javac/danglingDep/DepX.java
class Compile127ce72bc5d9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/danglingDep");
        fixture("DepX.out",
                "DepX.java:15:1: compiler.warn.missing.deprecated.annotation\n- compiler.note.deprecated.filename: RefX.java\n- compiler.note.deprecated.recompile\n1 warning\n");
        fixture("DepX.java",
                "\n\n\n\n\n\nclass DepX\n{\n}\n\n/**\n * X.\n * @deprecated\n */\nclass X {\n}\n");
        fixture("RefX.java",
                "/*\n * Copyright (c) 2005, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n// This class is used to check whether a class has been marked deprecated or not.\nclass RefX\n{\n    void refX() {\n        X x = new X();\n    }\n}\n");
        checkCompile(false, "DepX.out", "-XDrawDiagnostics", "DepX.java", "RefX.java");
    }
}
