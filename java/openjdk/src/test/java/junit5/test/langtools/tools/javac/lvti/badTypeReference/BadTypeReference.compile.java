// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lvti/badTypeReference/BadTypeReference.java
class Compiled653eb6199c1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lvti/badTypeReference");
        fixture("pkg/var.java",
                "/*\n * Copyright (c) 2017, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage pkg;\n\npublic class var {\n    public static Object x = \"\";\n}\n");
        fixture("pkg/nested/var/A.java",
                "/*\n * Copyright (c) 2017, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\npackage pkg.nested.var;\n\npublic class A {\n}\n");
        fixture("BadTypeReference.out",
                "BadTypeReference.java:14:9: compiler.err.illegal.ref.to.restricted.type: var\nBadTypeReference.java:15:21: compiler.err.illegal.ref.to.restricted.type: var\n2 errors\n");
        fixture("BadTypeReference.java",
                "\n\n\n\n\n\n\n\n\nimport pkg.*;\n\npublic class BadTypeReference {\n    void test(Object o) {\n        var<String> vs = null; //error\n        Object o2 = var.x; //error\n        pkg.nested.var.A a = new pkg.nested.var.A(); //ok\n    }\n}\n");
        checkCompile(false, null, "--release", "8", "pkg/var.java");
        checkCompile(false, null, "pkg/nested/var/A.java");
        checkCompile(true, "BadTypeReference.out", "-XDrawDiagnostics", "BadTypeReference.java");
    }
}
