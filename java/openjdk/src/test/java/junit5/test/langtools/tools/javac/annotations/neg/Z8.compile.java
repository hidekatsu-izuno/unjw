// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z8.java
class Compilefb9971a3e802Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z8.out",
                "Z8.java:11:15: compiler.err.intf.annotation.members.cant.have.params\n1 error\n");
        fixture("Z8.java",
                "\n\n\n\n\n\n\n\n\n@interface An {\n    int x(int y);\n}\n");
        checkCompile(true, "Z8.out", "-XDrawDiagnostics", "Z8.java");
    }
}
