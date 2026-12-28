// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/6511613/clss41701.java
class Compilee7c69befe267Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/6511613");
        fixture("clss41701.out",
                "clss41701.java:21:30: compiler.err.type.var.may.not.be.followed.by.other.bounds\n1 error\n");
        fixture("clss41701.java",
                "\n\n\n\n\n\n\n\n\n\n\n\nimport java.io.PrintStream;\n\ninterface clss41701i {\n    void run();\n}\n\nclass clss41701a<A extends clss41701i,\n                 B extends clss41701i,\n                 C extends A&B> {\n}\n");
        helper("JavacTestingAbstractProcessor.java");
        fixture("DummyProcessor.java", "/*\n * Copyright (c) 2010, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nimport javax.annotation.processing.*;\nimport javax.lang.model.*;\nimport javax.lang.model.element.*;\nimport java.util.Set;\n\npublic class DummyProcessor extends JavacTestingAbstractProcessor {\n   public boolean process(Set<? extends TypeElement> annotations,\n                  RoundEnvironment roundEnv) {\n       return true;\n   }\n}\n\n");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "DummyProcessor.java");
        checkCompile(true, "clss41701.out", "-XDrawDiagnostics", "clss41701.java");
        checkCompile(true, "clss41701.out", "-XDrawDiagnostics", "-processor", "DummyProcessor", "clss41701.java");
    }
}
