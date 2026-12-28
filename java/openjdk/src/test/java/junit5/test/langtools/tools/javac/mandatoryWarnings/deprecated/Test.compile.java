// OpenJDK 25 compiler fixture: test/langtools/tools/javac/mandatoryWarnings/deprecated/Test.java
class Compile328e6b85486dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/mandatoryWarnings/deprecated");
        fixture("Test1.out",
                "- compiler.note.deprecated.filename: A.java\n- compiler.note.deprecated.recompile\n");
        fixture("A.java",
                "/*\n * /nodynamiccopyright/\n *\n * Test code for Test.sh\n */\n\nclass A\n{\n    void f() {\n        A1 a1 = new A1();\n    }\n}\n\n@Deprecated\nclass A1 {\n}\n");
        fixture("Test2.out",
                "- compiler.note.deprecated.plural\n- compiler.note.deprecated.recompile\n");
        fixture("B.java",
                "/*\n * /nodynamiccopyright/\n *\n * Test code for Test.sh\n */\n\n\nclass B\n{\n    void f() {\n        B1 b1 = new B1();\n        B1 b1a = new B1();\n    }\n}\n\n\n@Deprecated\nclass B1 {\n}\n");
        fixture("Test3.out",
                "A.java:10:9: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nA.java:10:21: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\n2 warnings\n");
        fixture("Test3b.out",
                "A.java:10:9: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\n- compiler.note.deprecated.filename.additional: A.java\n1 warning\n");
        fixture("Test4.out",
                "A.java:10:9: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nA.java:10:21: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nB.java:11:9: compiler.warn.has.been.deprecated: B1, compiler.misc.unnamed.package\nB.java:11:21: compiler.warn.has.been.deprecated: B1, compiler.misc.unnamed.package\nB.java:12:9: compiler.warn.has.been.deprecated: B1, compiler.misc.unnamed.package\nB.java:12:22: compiler.warn.has.been.deprecated: B1, compiler.misc.unnamed.package\n6 warnings\n");
        fixture("Test4b.out",
                "A.java:10:9: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\n- compiler.note.deprecated.plural.additional\n1 warning\n");
        fixture("Test4c.out",
                "A.java:10:9: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nA.java:10:21: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\n- compiler.note.deprecated.filename: B.java\n2 warnings\n");
        fixture("Test4d.out",
                "A.java:10:9: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nA.java:10:21: compiler.warn.has.been.deprecated: A1, compiler.misc.unnamed.package\nB.java:11:9: compiler.warn.has.been.deprecated: B1, compiler.misc.unnamed.package\n- compiler.note.deprecated.filename.additional: B.java\n3 warnings\n");
        fixture("Test5.out",
                "Q.java:7:10: compiler.warn.has.been.deprecated: bar(), Q2\nP.java:10:18: compiler.warn.has.been.deprecated: foo(), Q\nQ.java:17:25: compiler.warn.has.been.deprecated: foo(), Q\n3 warnings\n");
        fixture("P.java",
                "/* /nodynamiccopyright/ */\n// P references Q, which will require Q to be attributed,\n// and therefore generate warnings about Q\n// In addition, P will generate warnings of its own\n// because it overrides deprecated methods in Q.\n\nclass P\n{\n    Q q = new Q() {\n            void foo() { } // warning: override deprecated method\n        };\n};\n");
        fixture("Q.java",
                "/* /nodynamiccopyright/ */\n// Q has overrides a deprecated method,\n// which will generate a warning when Q is entered\nclass Q extends Q2\n{\n    @Deprecated void foo() {  }\n    void bar() { }  // warning: override deprecated method\n}\n\nclass Q2 {\n    @Deprecated void bar() { }\n}\n\n// Q3 is not required in order to compile Q or Q2,\n// and will therefore be attributed later\nclass Q3 {\n    void baz() { new Q().foo(); } // warning: call deprecated method\n}\n");
        fixture("Test5b.out",
                "Q.java:7:10: compiler.warn.has.been.deprecated: bar(), Q2\nP.java:10:18: compiler.warn.has.been.deprecated: foo(), Q\n- compiler.note.deprecated.filename.additional: Q.java\n2 warnings\n");
        checkCompile(false, "Test1.out", "-XDrawDiagnostics", "A.java");
        checkCompile(false, "Test1.out", "-XDrawDiagnostics", "-nowarn", "A.java");
        checkCompile(false, "Test1.out", "-XDrawDiagnostics", "-Xmaxwarns", "1", "A.java");
        checkCompile(false, "Test2.out", "-XDrawDiagnostics", "A.java", "B.java");
        checkCompile(false, "Test2.out", "-XDrawDiagnostics", "-nowarn", "A.java", "B.java");
        checkCompile(false, "Test2.out", "-XDrawDiagnostics", "-Xmaxwarns", "1", "A.java", "B.java");
        checkCompile(false, "Test3.out", "-XDrawDiagnostics", "-Xlint:deprecation", "A.java");
        checkCompile(false, "Test3.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:deprecation", "A.java");
        checkCompile(false, "Test3b.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:deprecation", "-Xmaxwarns", "1", "A.java");
        checkCompile(false, "Test4.out", "-XDrawDiagnostics", "-Xlint:deprecation", "A.java", "B.java");
        checkCompile(false, "Test4.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:deprecation", "A.java", "B.java");
        checkCompile(false, "Test4b.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:deprecation", "-Xmaxwarns", "1", "A.java", "B.java");
        checkCompile(false, "Test4c.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:deprecation", "-Xmaxwarns", "2", "A.java", "B.java");
        checkCompile(false, "Test4d.out", "-XDrawDiagnostics", "-nowarn", "-Xlint:deprecation", "-Xmaxwarns", "3", "A.java", "B.java");
        checkCompile(false, "Test5.out", "-XDrawDiagnostics", "-Xlint:deprecation", "P.java", "Q.java");
        checkCompile(false, "Test5b.out", "-XDrawDiagnostics", "-Xlint:deprecation", "-Xmaxwarns", "2", "P.java", "Q.java");
    }
}
