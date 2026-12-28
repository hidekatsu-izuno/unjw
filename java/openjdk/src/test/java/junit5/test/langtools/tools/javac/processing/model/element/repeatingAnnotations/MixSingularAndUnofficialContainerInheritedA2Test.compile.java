// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/model/element/repeatingAnnotations/MixSingularAndUnofficialContainerInheritedA2Test.java
class Compile714b29cd3ebfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/model/element/repeatingAnnotations");
        fixture("MixSingularAndUnofficialContainerInheritedA2Test.java",
                "/*\n * Copyright (c) 2013, 2019, Oracle and/or its affiliates. All rights reserved.\n * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.\n *\n * This code is free software; you can redistribute it and/or modify it\n * under the terms of the GNU General Public License version 2 only, as\n * published by the Free Software Foundation.\n *\n * This code is distributed in the hope that it will be useful, but WITHOUT\n * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or\n * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License\n * version 2 for more details (a copy is included in the LICENSE file that\n * accompanied this code).\n *\n * You should have received a copy of the GNU General Public License version\n * 2 along with this work; if not, write to the Free Software Foundation,\n * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.\n *\n * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA\n * or visit www.oracle.com if you need additional information or have any\n * questions.\n */\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n@FooInherited(0)\nclass K {}\n\n@ExpectedBase(\n        value = FooInherited.class,\n        getAnnotation = \"@FooInherited(3)\",\n        getAnnotationsByType = {\"@FooInherited(3)\"},\n        getAllAnnotationMirrors = {\n            \"@FooInherited(3)\",\n            \"@UnofficialInheritedContainer({@FooInherited(1), @FooInherited(2)})\",\n            \"ExpectedBase\",\n            \"ExpectedContainer\"\n        },\n        getAnnotationMirrors = {\n            \"@UnofficialInheritedContainer({@FooInherited(1), @FooInherited(2)})\",\n            \"@FooInherited(3)\",\n            \"ExpectedBase\",\n            \"ExpectedContainer\"\n        })\n@ExpectedContainer(\n        value = UnofficialInheritedContainer.class,\n        getAnnotation = \"@UnofficialInheritedContainer(\"\n        + \"{@FooInherited(1), @FooInherited(2)})\",\n        getAnnotationsByType = {\"@UnofficialInheritedContainer(\"\n                + \"{@FooInherited(1), @FooInherited(2)})\"})\n@UnofficialInheritedContainer({@FooInherited(1), @FooInherited(2)})\n@FooInherited(3)\nclass MixSingularAndUnofficialContainerInheritedA2Test extends K {}\n");
        helper("JavacTestingAbstractProcessor.java");
        helper("ElementRepAnnoTester.java");
        helper("Bar.java");
        helper("BarContainer.java");
        helper("BarContainerContainer.java");
        helper("BarInherited.java");
        helper("BarInheritedContainer.java");
        helper("BarInheritedContainerContainer.java");
        helper("ExpectedBase.java");
        helper("ExpectedContainer.java");
        helper("Foo.java");
        helper("FooInherited.java");
        helper("UnofficialContainer.java");
        helper("UnofficialInheritedContainer.java");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "ElementRepAnnoTester.java", "Bar.java", "BarContainer.java", "BarContainerContainer.java", "BarInherited.java", "BarInheritedContainer.java", "BarInheritedContainerContainer.java", "ExpectedBase.java", "ExpectedContainer.java", "Foo.java", "FooInherited.java", "UnofficialContainer.java", "UnofficialInheritedContainer.java");
        checkCompile(false, null, "-processor", "ElementRepAnnoTester", "-proc:only", "MixSingularAndUnofficialContainerInheritedA2Test.java");
    }
}
