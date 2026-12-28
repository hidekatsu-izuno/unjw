// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4848619/T4848619b.java
class Compileda85d9998249Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T4848619");
        fixture("T4848619b.out",
                "T4848619b.java:11:13: compiler.err.illegal.self.ref\n1 error\n");
        fixture("T4848619b.java",
                "\n\n\n\n\n\n\n\npublic class T4848619b {\n    int getX() { return y; }\n    int y = y;\n}\n");
        checkCompile(true, "T4848619b.out", "-XDrawDiagnostics", "T4848619b.java");
    }
}
