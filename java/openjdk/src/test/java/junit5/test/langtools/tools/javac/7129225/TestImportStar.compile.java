// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7129225/TestImportStar.java
class Compile1524cb10d309Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7129225");
        fixture("NegTest.out",
                "TestImportStar.java:16:8: compiler.err.doesnt.exist: xxx\n1 error\n");
        fixture("TestImportStar.java",
                "\n\n\n\n\n\n\n\n\n\n\n\n //The @compile/fail... verifies that the fix doesn't break the normal compilation of import xxx.*\n //The @comple/ref... verifies the fix fixes the bug\n\nimport xxx.*;\n\n@Anno\npublic class TestImportStar {\n}\n");
        fixture("Anno.java",
                "/*\n * Copyright (c) 2012, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Target;\n\n@Target(ElementType.TYPE)\npublic @interface Anno {\n}\n");
        fixture("AnnoProcessor.java",
                "/*\n * Copyright (c) 2012, 2021, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\nimport java.util.Set;\nimport javax.annotation.processing.*;\nimport javax.lang.model.SourceVersion;\nimport javax.lang.model.element.TypeElement;\n\n@SupportedAnnotationTypes(\"Anno\")\npublic class AnnoProcessor extends JavacTestingAbstractProcessor {\n    @Override\n    public SourceVersion getSupportedSourceVersion() {\n        return SourceVersion.latest();\n    }\n\n    @Override\n    public boolean process(Set<? extends TypeElement> set, RoundEnvironment re) {\n        messager.printNote(\"RUNNING - lastRound = \" + re.processingOver());\n        return true;\n    }\n}\n\n");
        fixture("TestImportStar.out",
                "- compiler.note.proc.messager: RUNNING - lastRound = false\nTestImportStar.java:16:8: compiler.err.doesnt.exist: xxx\n- compiler.note.proc.messager: RUNNING - lastRound = true\n1 error\n");
        helper("JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java");
        checkCompile(true, "NegTest.out", "-XDrawDiagnostics", "TestImportStar.java");
        checkCompile(false, null, "Anno.java", "AnnoProcessor.java");
        checkCompile(true, "TestImportStar.out", "-XDrawDiagnostics", "-processor", "AnnoProcessor", "-proc:only", "TestImportStar.java");
    }
}
