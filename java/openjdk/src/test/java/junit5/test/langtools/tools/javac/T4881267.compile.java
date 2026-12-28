// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4881267.java
class Compile8d6fcdb43619Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T4881267.out",
                "T4881267.java:10:21: compiler.err.instanceof.reifiable.not.safe: java.lang.Object, T\n1 error\n");
        fixture("T4881267.java",
                "\n\n\n\n\n\n\nclass T4881267 {\n    <T> void m(Object o) {\n        boolean b = o instanceof T;\n    }\n}\n");
        checkCompile(true, "T4881267.out", "-XDrawDiagnostics", "T4881267.java");
    }
}
