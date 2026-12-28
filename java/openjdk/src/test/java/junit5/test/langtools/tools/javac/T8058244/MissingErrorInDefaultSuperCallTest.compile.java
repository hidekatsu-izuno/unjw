// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8058244/MissingErrorInDefaultSuperCallTest.java
class Compile5d5b12fec8beTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8058244");
        fixture("MissingErrorInDefaultSuperCallTest.out",
                "MissingErrorInDefaultSuperCallTest.java:20:21: compiler.err.illegal.default.super.call: MissingErrorInDefaultSuperCallTest.I, (compiler.misc.redundant.supertype: MissingErrorInDefaultSuperCallTest.I, MissingErrorInDefaultSuperCallTest.J)\n1 error\n");
        fixture("MissingErrorInDefaultSuperCallTest.java",
                "\n\n\n\n\n\n\n\n\n\npublic class MissingErrorInDefaultSuperCallTest {\n    interface I {\n        default int f(){return 0;}\n    }\n\n    class J implements I {}\n\n    class T extends J implements I {\n        public int f() {\n            return I.super.f();\n        }\n    }\n}\n");
        checkCompile(true, "MissingErrorInDefaultSuperCallTest.out", "-XDrawDiagnostics", "MissingErrorInDefaultSuperCallTest.java");
    }
}
