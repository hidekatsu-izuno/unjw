// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/static/import/StaticImport3.java
class Compilea60a65e3ef48Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/static/import");
        fixture("StaticImport3.out",
                "StaticImport3.java:13:9: compiler.err.cant.resolve.location.args: kindname.method, m, , , (compiler.misc.location: kindname.class, StaticImport3, null)\n1 error\n");
        fixture("StaticImport3.java",
                "\n\n\n\n\n\n\n\nimport static pkg.C.*;\n\nclass StaticImport3 {\n    void test() {\n        m();\n    }\n}\n");
        fixture("pkg/C.java", "/*\n * Copyright (c) 2012, 2013, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage pkg;\n\npublic class C implements A { }\n");
        checkCompile(true, "StaticImport3.out", "-XDrawDiagnostics", "-XDallowStaticInterfaceMethods", "StaticImport3.java");
    }
}
