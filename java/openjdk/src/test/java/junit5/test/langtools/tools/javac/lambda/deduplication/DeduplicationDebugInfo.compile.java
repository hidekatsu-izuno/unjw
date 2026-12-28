// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/deduplication/DeduplicationDebugInfo.java
class Compilea37ec3690c84Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/deduplication");
        fixture("DeduplicationDebugInfo.out",
                "DeduplicationDebugInfo.java:39:39: compiler.note.verbose.l2m.deduplicate: lambda$f$0(java.lang.Object)\n");
        fixture("DeduplicationDebugInfo.java",
                "/*\n * Copyright (c) 2021, Google LLC. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\nimport java.util.function.Function;\n\nclass DeduplicationDebugInfoTest {\n    void f() {\n        Function<Object, Integer> f = x -> x.hashCode();\n        Function<Object, Integer> g = x -> x.hashCode();\n    }\n}\n");
        fixture("DeduplicationDebugInfo_none.out",
                "");
        checkCompile(false, "DeduplicationDebugInfo.out", "-XDrawDiagnostics", "-XDdebug.dumpLambdaToMethodDeduplication", "-g:none", "DeduplicationDebugInfo.java");
        checkCompile(false, "DeduplicationDebugInfo_none.out", "-XDrawDiagnostics", "-XDdebug.dumpLambdaToMethodDeduplication", "DeduplicationDebugInfo.java");
        checkCompile(false, "DeduplicationDebugInfo_none.out", "-XDrawDiagnostics", "-XDdebug.dumpLambdaToMethodDeduplication", "-g:lines", "DeduplicationDebugInfo.java");
        checkCompile(false, "DeduplicationDebugInfo_none.out", "-XDrawDiagnostics", "-XDdebug.dumpLambdaToMethodDeduplication", "-g:vars", "DeduplicationDebugInfo.java");
        checkCompile(false, "DeduplicationDebugInfo_none.out", "-XDrawDiagnostics", "-XDdebug.dumpLambdaToMethodDeduplication", "-g:lines,vars", "DeduplicationDebugInfo.java");
    }
}
