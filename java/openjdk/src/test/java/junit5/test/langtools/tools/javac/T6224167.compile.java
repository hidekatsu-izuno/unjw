// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6224167.java
class Compileed8628cf7422Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6224167.out",
                "T6224167.java:11:10: compiler.err.array.and.varargs: printf(java.lang.String,java.lang.Object...), printf(java.lang.String,java.lang.Object[]), T6224167\n1 error\n");
        fixture("T6224167.java",
                "\n\n\n\n\n\n\nclass T6224167\n{\n    void printf(String s, Object[] args) { }\n    void printf(String s, Object... args) { }\n}\n");
        checkCompile(true, "T6224167.out", "-XDrawDiagnostics", "T6224167.java");
    }
}
