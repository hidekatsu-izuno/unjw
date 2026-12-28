// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/errors/TestParseErrors/TestParseErrors.java
class Compile0ada1d32106bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/errors/TestParseErrors");
        fixture("TestParseErrors.out",
                "ParseErrors.java:15:37: compiler.err.expected: token.identifier\nParseErrors.java:16:1: compiler.err.illegal.start.of.type\n2 errors\n");
        fixture("ParseErrors.java",
                "/* /nodynamiccopyright/ */\nimport java.util.List;\nimport java.util.Vector;\n\nclass test {\n\n    public String m(List<? extends String> v, String s ) {\n        return null;\n    }\n\n    public String m2(Vector<String> vs, String s) {\n        return null;\n    }\n\n    public void m3(testclass<String>,\n}\n\nclass testclass<T> {\n    T t;\n}\n");
        helper("JavacTestingAbstractProcessor.java");
        fixture("TestParseErrors.java", "/*\n * Copyright (c) 2010, 2015, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.util.*;\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.*;\n\npublic class TestParseErrors extends JavacTestingAbstractProcessor {\n\n    public boolean process(Set<? extends TypeElement> annotations,\n                           RoundEnvironment roundEnvironment) {\n        throw new Error(\"Should not be called\");\n    }\n}\n");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "TestParseErrors.java");
        checkCompile(true, "TestParseErrors.out", "-XDrawDiagnostics", "-proc:only", "-processor", "TestParseErrors", "ParseErrors.java");
    }
}
