// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ExtraneousEquals.java
class Compilebe8c122ab406Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ExtraneousEquals.out",
                "ExtraneousEquals.java:10:23: compiler.err.illegal.start.of.expr\nExtraneousEquals.java:10:24: compiler.err.illegal.start.of.expr\nExtraneousEquals.java:10:26: compiler.err.illegal.array.creation.both.dimension.and.initialization\n3 errors\n");
        fixture("ExtraneousEquals.java",
                "\n\n\n\n\n\n\n\npublic class ExtraneousEquals {\n  int[] foo = new int[=] { 1, 2, 3 };\n}\n");
        checkCompile(true, "ExtraneousEquals.out", "-XDrawDiagnostics", "ExtraneousEquals.java");
    }
}
