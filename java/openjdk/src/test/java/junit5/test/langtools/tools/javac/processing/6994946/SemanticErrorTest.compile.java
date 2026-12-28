// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/6994946/SemanticErrorTest.java
class Compileb8823d035501Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/6994946");
        fixture("SemanticErrorTest.1.out",
                "SemanticErrorTest.java:13:46: compiler.err.repeated.interface\n1 error\n");
        fixture("SemanticErrorTest.java",
                "\n\n\n\n\n\n\n\n\n\n\n\nclass SemanticErrorTest implements Runnable, Runnable {\n    public void run() { }\n}\n");
        fixture("SemanticErrorTest.2.out",
                "- compiler.err.proc.messager: Deliberate Error\nSemanticErrorTest.java:13:1: compiler.err.proc.messager: Deliberate Error on Trees\nSemanticErrorTest.java:13:46: compiler.err.repeated.interface\n3 errors\n");
        helper("JavacTestingAbstractProcessor.java");
        fixture("TestProcessor.java", "/*\n * Copyright (c) 2010, 2021, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nimport java.util.*;\nimport javax.annotation.processing.*;\nimport javax.lang.model.*;\nimport javax.lang.model.element.*;\nimport static javax.tools.Diagnostic.Kind.*;\n\nimport com.sun.source.util.TreePath;\nimport com.sun.source.util.Trees;\n\npublic class TestProcessor extends JavacTestingAbstractProcessor {\n   private int round = 0;\n\n   public boolean process(Set<? extends TypeElement> annotations,\n                  RoundEnvironment roundEnv) {\n        if (++round == 1) {\n            messager.printError(\"Deliberate Error\");\n            Trees trees = Trees.instance(processingEnv);\n            TreePath elPath = trees.getPath(roundEnv.getRootElements().iterator().next());\n            trees.printMessage(ERROR, \"Deliberate Error on Trees\",\n                               elPath.getLeaf(), elPath.getCompilationUnit());\n        }\n        return false;\n   }\n}\n\n");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "TestProcessor.java");
        checkCompile(true, "SemanticErrorTest.1.out", "-XDrawDiagnostics", "-processor", "TestProcessor", "SemanticErrorTest.java");
        checkCompile(true, "SemanticErrorTest.2.out", "-XDrawDiagnostics", "-XDonlySyntaxErrorsUnrecoverable", "-processor", "TestProcessor", "SemanticErrorTest.java");
    }
}
