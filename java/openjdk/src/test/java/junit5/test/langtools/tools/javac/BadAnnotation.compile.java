// OpenJDK 25 compiler fixture: test/langtools/tools/javac/BadAnnotation.java
class Compile5d815a6ab1aeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("BadAnnotation.out",
                "BadAnnotation.java:11:29: compiler.err.intf.annotation.members.cant.have.params\n1 error\n");
        fixture("BadAnnotation.java",
                "\n\n\n\n\n\n\n\n   @BadAnnotation(1)\n   @interface BadAnnotation {\n           int value(int... illegal);\n   }\n");
        checkCompile(true, "BadAnnotation.out", "-XDrawDiagnostics", "BadAnnotation.java");
    }
}
