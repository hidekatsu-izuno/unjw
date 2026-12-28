// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DA_DUConstructors.java
class Compile6d42c1e73ab4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DA_DUConstructors.out",
                "DA_DUConstructors.java:22:17: compiler.err.var.might.already.be.assigned: x\nDA_DUConstructors.java:41:23: compiler.err.var.might.not.have.been.initialized: x\n2 errors\n");
        fixture("DA_DUConstructors.java",
                "\n\n\n\n\n\n\npublic class DA_DUConstructors {\n    // identity\n    class C1 {\n        final int x;\n        final int y = x + 1;\n        C1() {\n            x = 12;\n            super();\n        }\n    }\n\n    class C2 {\n        final int x;\n        C2() {\n            this(x = 3); // error\n        }\n        C2(int i) {\n            x = 4;\n        }\n    }\n\n    class C3 {\n        C3(int i) {}\n    }\n    class C4 extends C3 {\n        final int x;\n        C4() {\n            super(x = 3); // ok\n        }\n    }\n\n    class C5 {\n        final int x;\n        final int y = x + 1; // x is not DA\n        C5() {\n            x = 12; super();\n        }\n        C5(int i) {\n            /* no prologue */\n            x = i;\n        }\n    }\n}\n");
        checkCompile(true, "DA_DUConstructors.out", "-XDrawDiagnostics", "DA_DUConstructors.java");
    }
}
