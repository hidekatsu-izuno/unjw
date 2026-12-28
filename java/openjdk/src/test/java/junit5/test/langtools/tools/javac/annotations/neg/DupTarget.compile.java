// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/DupTarget.java
class Compilef86160ba16adTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("DupTarget.out",
                "DupTarget.java:12:53: compiler.err.repeated.annotation.target\n1 error\n");
        fixture("DupTarget.java",
                "\n\n\n\n\n\n\n\n\nimport static java.lang.annotation.ElementType.*;\n\n@java.lang.annotation.Target({TYPE, FIELD, PACKAGE, FIELD})\n@interface DupTarget {\n}\n");
        checkCompile(true, "DupTarget.out", "-XDrawDiagnostics", "DupTarget.java");
    }
}
