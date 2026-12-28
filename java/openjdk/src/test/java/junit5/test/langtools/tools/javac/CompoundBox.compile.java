// OpenJDK 25 compiler fixture: test/langtools/tools/javac/CompoundBox.java
class Compile84138ecf11c3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("CompoundBox.out",
                "CompoundBox.java:12:19: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.Float)\n1 error\n");
        fixture("CompoundBox.java",
                "\n\n\n\n\n\n\n\n\nclass CompoundBox {\n    {\n        Float f = 3;\n    }\n}\n");
        checkCompile(true, "CompoundBox.out", "-XDrawDiagnostics", "CompoundBox.java");
    }
}
