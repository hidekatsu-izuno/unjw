// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/GenerateAndError.java
class Compilea4eeed0c5193Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing");
        fixture("GenerateAndError.out",
                "- compiler.err.proc.messager: error\nGenerateAndErrorTest.java:2:60: compiler.err.cant.resolve: kindname.class, ExtraExtra, , \n2 errors\n");
        fixture("GenerateAndErrorTest.java",
                "/* /nodynamiccopyright/ */\npublic class GenerateAndErrorTest extends Extra implements ExtraExtra {}\n");
        helper("JavacTestingAbstractProcessor.java");
        fixture("GenerateAndError.java", "/*\n * Copyright (c) 2019, 2021, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.io.IOException;\nimport java.io.Writer;\nimport java.util.*;\n\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.*;\n\n\npublic class GenerateAndError extends JavacTestingAbstractProcessor {\n    int round = 0;\n    @Override\n    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment roundEnv) {\n        if (round++ == 0) {\n            try (Writer w = processingEnv.getFiler().createSourceFile(\"Extra\").openWriter()) {\n                w.write(\"public class Extra {}\");\n            } catch (IOException ex) {\n                throw new IllegalStateException(ex);\n            }\n            processingEnv.getMessager().printError(\"error\");\n        }\n        return false;\n    }\n}\n");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "GenerateAndError.java");
        checkCompile(true, "GenerateAndError.out", "-XDrawDiagnostics", "-processor", "GenerateAndError", "GenerateAndErrorTest.java");
    }
}
