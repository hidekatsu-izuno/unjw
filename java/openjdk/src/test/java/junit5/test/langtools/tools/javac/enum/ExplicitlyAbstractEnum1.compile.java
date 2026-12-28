// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/ExplicitlyAbstractEnum1.java
class Compile5756a64dab20Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("ExplicitlyAbstractEnum1.out",
                "ExplicitlyAbstractEnum1.java:9:10: compiler.err.mod.not.allowed.here: abstract\n1 error\n");
        fixture("ExplicitlyAbstractEnum1.java",
                "\n\n\n\n\n\n\n\nabstract enum ExplicitlyAbstractEnum1 {\n    FE,\n    FI,\n    FO,\n    FUM;\n}\n");
        checkCompile(true, "ExplicitlyAbstractEnum1.out", "-XDrawDiagnostics", "ExplicitlyAbstractEnum1.java");
    }
}
