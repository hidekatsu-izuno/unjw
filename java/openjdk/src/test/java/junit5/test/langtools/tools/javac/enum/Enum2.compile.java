// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/Enum2.java
class Compiled4c8322f18f0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("Enum2.out",
                "Enum2.java:10:29: compiler.err.cant.inherit.from.final: Enum2.e1\nEnum2.java:10:12: compiler.err.enum.types.not.extensible\n2 errors\n");
        fixture("Enum2.java",
                "\n\n\n\n\n\n\npublic class Enum2 {\n    enum e1 { red, green, blue }\n    static class e2 extends e1 {}\n}\n");
        checkCompile(true, "Enum2.out", "-XDrawDiagnostics", "Enum2.java");
    }
}
