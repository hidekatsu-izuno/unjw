// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6734819/T6734819c.java
class Compile8b536f62f50bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6734819");
        fixture("T6734819c.out",
                "[attribute Y]\n[flow Y]\n[warn Y]\n[attribute W]\n[flow W]\n[warn W]\n[attribute Z]\n[flow Z]\nT6734819c.java:15:11: compiler.err.unreachable.stmt\n1 error\n");
        fixture("T6734819c.java",
                "\n\n\n\n\n\n\n\nclass Y extends W {}\nclass W extends Z {}\n\nclass Z {\n    void m(Z z) {\n        return;\n        W w = (W)z;\n    }\n}\n");
        checkCompile(true, "T6734819c.out", "-XDrawDiagnostics", "-Xlint:all", "-XDverboseCompilePolicy", "T6734819c.java");
    }
}
