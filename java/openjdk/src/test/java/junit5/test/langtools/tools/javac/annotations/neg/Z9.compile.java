// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z9.java
class Compile67726dcbdffdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z9.out",
                "Z9.java:11:6: compiler.err.intf.annotation.members.cant.have.type.params\n1 error\n");
        fixture("Z9.java",
                "\n\n\n\n\n\n\n\n\n@interface An {\n    <T> int x();\n}\n");
        checkCompile(true, "Z9.out", "-XDrawDiagnostics", "Z9.java");
    }
}
