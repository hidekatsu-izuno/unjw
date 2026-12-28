// OpenJDK 25 compiler fixture: test/langtools/tools/javac/mandatoryWarnings/unchecked/Test.java
class Compile4c3163bae8d3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/mandatoryWarnings/unchecked");
        fixture("Test1.out",
                "- compiler.note.unchecked.filename: A.java\n- compiler.note.unchecked.recompile\n");
        fixture("A.java",
                "/*\n * /nodynamiccopyright/\n *\n * Test code for Test.sh\n */\n\nimport java.util.ArrayList;\nimport java.util.List;\n\nclass A\n{\n    void f() {\n        List l = new ArrayList<String>();\n        l.add(\"abc\");\n        l.add(\"def\");\n    }\n}\n");
        fixture("Test2.out",
                "- compiler.note.unchecked.plural\n- compiler.note.unchecked.recompile\n");
        fixture("B.java",
                "/*\n * /nodynamiccopyright/\n *\n * Test code for Test.sh\n */\n\nimport java.util.ArrayList;\nimport java.util.List;\n\nclass B\n{\n    void f() {\n        List l = new ArrayList<String>();\n        l.add(\"abc\");\n        l.add(\"def\");\n        l.add(\"ghi\");\n    }\n}\n");
        fixture("Test3.out",
                "A.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nA.java:15:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n2 warnings\n");
        fixture("Test3b.out",
                "A.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n- compiler.note.unchecked.filename.additional: A.java\n1 warning\n");
        fixture("Test4.out",
                "A.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nA.java:15:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nB.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nB.java:15:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nB.java:16:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n5 warnings\n");
        fixture("Test4b.out",
                "A.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n- compiler.note.unchecked.plural.additional\n1 warning\n");
        fixture("Test4c.out",
                "A.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nA.java:15:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n- compiler.note.unchecked.filename: B.java\n2 warnings\n");
        fixture("Test4d.out",
                "A.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nA.java:15:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nB.java:14:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n- compiler.note.unchecked.filename.additional: B.java\n3 warnings\n");
        fixture("PolymorphicMethodTest.out",
                "PolymorphicMethodTest.java:10:31: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Object, V\n1 warning\n");
        fixture("PolymorphicMethodTest.java",
                "/*\n * /nodynamiccopyright/\n */\n\nimport java.lang.invoke.VarHandle;\n\nclass PolymorphicMethodTest<V> {\n    VarHandle vh;\n    V method(Object obj) {\n        return (V)vh.getAndSet(this, obj);\n    }\n}\n");
        fixture("PolymorphicMethodTest_Source23.out",
                "- compiler.warn.source.no.system.modules.path: 23, (compiler.misc.source.no.system.modules.path: 23)\n1 warning\n");
        checkCompile(false, "Test1.out", "-XDrawDiagnostics", "A.java");
        checkCompile(false, "Test1.out", "-XDrawDiagnostics", "-nowarn", "A.java");
        checkCompile(false, "Test1.out", "-XDrawDiagnostics", "-Xmaxwarns", "1", "A.java");
        checkCompile(false, "Test2.out", "-XDrawDiagnostics", "A.java", "B.java");
        checkCompile(false, "Test2.out", "-XDrawDiagnostics", "-nowarn", "A.java", "B.java");
        checkCompile(false, "Test2.out", "-XDrawDiagnostics", "-Xmaxwarns", "1", "A.java", "B.java");
        checkCompile(false, "Test3.out", "-XDrawDiagnostics", "-Xlint:unchecked", "A.java");
        checkCompile(false, "Test3.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:unchecked", "A.java");
        checkCompile(false, "Test3b.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:unchecked", "-Xmaxwarns", "1", "A.java");
        checkCompile(false, "Test4.out", "-XDrawDiagnostics", "-Xlint:unchecked", "A.java", "B.java");
        checkCompile(false, "Test4.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:unchecked", "A.java", "B.java");
        checkCompile(false, "Test4b.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:unchecked", "-Xmaxwarns", "1", "A.java", "B.java");
        checkCompile(false, "Test4c.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:unchecked", "-Xmaxwarns", "2", "A.java", "B.java");
        checkCompile(false, "Test4d.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:unchecked", "-Xmaxwarns", "3", "A.java", "B.java");
        checkCompile(false, "PolymorphicMethodTest.out", "-XDrawDiagnostics", "-Xlint:unchecked", "PolymorphicMethodTest.java");
        checkCompile(false, "PolymorphicMethodTest_Source23.out", "-XDrawDiagnostics", "-Xlint:unchecked", "-source", "23", "PolymorphicMethodTest.java");
    }
}
