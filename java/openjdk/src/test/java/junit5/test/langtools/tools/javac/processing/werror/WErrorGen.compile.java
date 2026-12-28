// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/werror/WErrorGen.java
class Compile9afcee5ebb74Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/werror");
        fixture("WErrorGen.java",
                "/*\n * Copyright (c) 2010, 2015, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.io.*;\nimport java.util.*;\nimport javax.annotation.processing.*;\nimport javax.lang.model.*;\nimport javax.lang.model.element.*;\nimport javax.tools.*;\n\npublic class WErrorGen extends JavacTestingAbstractProcessor {\n    @Override\n    public boolean process(Set<? extends TypeElement> annotations,\n                           RoundEnvironment roundEnv) {\n        if (++round == 1) {\n            try {\n                JavaFileObject fo = filer.createSourceFile(\"Gen\");\n                try (Writer out = fo.openWriter()) {\n                    out.write(\"import java.util.*; class Gen { List l; }\");\n                }\n            } catch (IOException e) {\n            }\n        }\n        return true;\n    }\n\n    int round = 0;\n}\n");
        fixture("WErrorGen.out",
                "Gen.java:1:33: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        helper("JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "WErrorGen.java");
        checkCompile(false, null, "-proc:only", "-processor", "WErrorGen", "WErrorGen.java");
        checkCompile(true, "WErrorGen.out", "-XDrawDiagnostics", "-Werror", "-Xlint:rawtypes", "-processor", "WErrorGen", "WErrorGen.java");
    }
}
