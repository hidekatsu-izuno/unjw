// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/FauxEnum1.java
class Compileca7d80c35bbeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("FauxEnum1.out",
                "FauxEnum1.java:10:8: compiler.err.enum.no.subclassing\n- compiler.note.unchecked.filename: FauxEnum1.java\n- compiler.note.unchecked.recompile\n1 error\n");
        fixture("FauxEnum1.java",
                "\n\n\n\n\n\n\n\n\npublic class FauxEnum1 extends java.lang.Enum {\n    private FauxEnum1() {\n        // super(\"\", 0);\n    }\n}\n");
        checkCompile(true, "FauxEnum1.out", "-XDrawDiagnostics", "FauxEnum1.java");
    }
}
