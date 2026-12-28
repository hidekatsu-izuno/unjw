// OpenJDK 25 compiler fixture: test/langtools/tools/javac/missingSuperRecovery/MissingSuperRecovery.java
class Compile766d8a4c0b36Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/missingSuperRecovery");
        fixture("MissingSuperRecovery.out",
                "MissingSuperRecovery.java:15:43: compiler.err.cant.access: base, (compiler.misc.class.file.not.found: base)\n1 error\n");
        fixture("MissingSuperRecovery.java",
                "\n\n\n\n\n\n\n\n\n\n// Requires \"golden\" class file 'impl.class', which contains\n// a reference to a superclass at a location no longer on the classpath.\n// Note that this test should elicit an error, but should not cause a compiler crash.\n\npublic class MissingSuperRecovery extends impl {\n  private String workdir=\"\";\n}\n");
        fixture("impl.jasm", "/*\n * Copyright (c) 2015, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nsuper public class impl\n\timplements base\n\tversion 45:3\n{\n\npublic Method \"<init>\":\"()V\"\n\tstack 1 locals 1\n{\n\t\taload_0;\n\t\tinvokespecial\tMethod java/lang/Object.\"<init>\":\"()V\";\n\t\treturn;\n}\n\npublic Method run:\"()V\"\n\tstack 0 locals 1\n{\n\t\treturn;\n}\n\n}");
        assemble("jasm", "impl.jasm");
        checkCompile(true, "MissingSuperRecovery.out", "-XDrawDiagnostics", "MissingSuperRecovery.java");
    }
}
