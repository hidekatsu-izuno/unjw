// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z14.java
class Compile17d27fda0e2eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z14.out",
                "Z14.java:10:15: compiler.err.intf.annotation.cant.have.type.params: An\n1 error\n");
        fixture("Z14.java",
                "\n\n\n\n\n\n\n\n\n@interface An<T> {\n    int a();\n}\n");
        checkCompile(true, "Z14.out", "-XDrawDiagnostics", "Z14.java");
    }
}
