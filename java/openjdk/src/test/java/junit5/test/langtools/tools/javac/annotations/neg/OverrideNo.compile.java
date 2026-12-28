// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/OverrideNo.java
class Compile151b93ba4d2eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("OverrideNo.out",
                "OverrideNo.java:16:5: compiler.err.method.does.not.override.superclass\n1 error\n");
        fixture("OverrideNo.java",
                "\n\n\n\n\n\n\n\n\npackage overrideNo;\n\nabstract class A {\n}\n\nclass B extends A {\n    @Override void f() {}\n}\n");
        checkCompile(true, "OverrideNo.out", "-XDrawDiagnostics", "OverrideNo.java");
    }
}
