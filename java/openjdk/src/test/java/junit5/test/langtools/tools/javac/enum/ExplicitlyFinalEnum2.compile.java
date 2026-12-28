// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/ExplicitlyFinalEnum2.java
class Compile02a9c3d21df8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("ExplicitlyFinalEnum2.out",
                "ExplicitlyFinalEnum2.java:9:7: compiler.err.mod.not.allowed.here: final\n1 error\n");
        fixture("ExplicitlyFinalEnum2.java",
                "\n\n\n\n\n\n\n\nfinal enum ExplicitlyFinalEnum2 {\n    FE {\n        void foo() {return;}\n    };\n\n    abstract void foo();\n}\n");
        checkCompile(true, "ExplicitlyFinalEnum2.out", "-XDrawDiagnostics", "ExplicitlyFinalEnum2.java");
    }
}
