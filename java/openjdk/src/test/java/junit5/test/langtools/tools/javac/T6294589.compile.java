// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6294589.java
class Compile2cc68ec2f4e7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6294589.java",
                "/*\n * Copyright (c) 2005, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\nimport java.util.ArrayList;\n\npublic class T6294589 {\n    private void testme( boolean check ) {\n        ArrayList<Integer> aList = new ArrayList<Integer>();\n\n        for( @SuppressWarnings(\"unchecked\") Integer i : aList ) {\n            System.out.println( \"checking\" );\n        }\n\n        for( @SuppressWarnings(\"unusedLocal\") Integer i : aList ) {\n            System.out.println( \"checking\" );\n        }\n    }\n}\n");
        checkCompile(false, null, "T6294589.java");
    }
}
