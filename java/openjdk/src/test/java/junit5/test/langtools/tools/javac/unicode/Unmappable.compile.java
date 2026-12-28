// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/Unmappable.java
class Compilec22f719808d2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("Unmappable.out",
                "Unmappable.java:12:18: compiler.err.illegal.char.for.encoding: E4, ascii\n1 error\n");
        fixture("Unmappable.java",
                "\n\n\n\n\n\n\n\n\n// example from 4766897\npublic class Unmappable {\n    String s = \"zähler\";\n}\n");
        rewriteLatin1("Unmappable.java");
        checkCompile(true, "Unmappable.out", "-XDrawDiagnostics", "-encoding", "ascii", "Unmappable.java");
    }
}
