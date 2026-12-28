// OpenJDK 25 compiler fixture: test/langtools/tools/javac/LocalClassCtorPrologue.java
class Compile897b389e436cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("LocalClassCtorPrologue.out",
                "LocalClassCtorPrologue.java:15:17: compiler.err.cant.ref.before.ctor.called: x\n1 error\n");
        fixture("LocalClassCtorPrologue.java",
                "\n\n\n\n\n\n\nclass LocalClassCtorPrologue {\n\n    int x;\n\n    LocalClassCtorPrologue() {\n        class Local {\n            {\n                x++;                // this should fail\n            }\n        }\n        super();\n    }\n\n    public class Inner {\n        public Inner() {\n            class Local {\n                {\n                    x++;            // this should work\n                }\n            };\n            super();\n        }\n    }\n}\n");
        checkCompile(true, "LocalClassCtorPrologue.out", "-XDrawDiagnostics", "LocalClassCtorPrologue.java");
    }
}
