// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/ExplicitlyFinalEnum1.java
class Compiledcc810edc356Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("ExplicitlyFinalEnum1.out",
                "ExplicitlyFinalEnum1.java:9:7: compiler.err.mod.not.allowed.here: final\n1 error\n");
        fixture("ExplicitlyFinalEnum1.java",
                "\n\n\n\n\n\n\n\nfinal enum ExplicitlyFinalEnum1 {\n    FE,\n    FI,\n    FO,\n    FUM;\n}\n");
        checkCompile(true, "ExplicitlyFinalEnum1.out", "-XDrawDiagnostics", "ExplicitlyFinalEnum1.java");
    }
}
