// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Cycle3.java
class Compile7a97c5d814c6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Cycle3.out",
                "Cycle3.java:17:9: compiler.err.cyclic.annotation.element: cycle3.A\n1 error\n");
        fixture("Cycle3.java",
                "\n\n\n\n\n\n\n\n\npackage cycle3;\n\nimport java.lang.annotation.Retention;\nimport static java.lang.annotation.RetentionPolicy.*;\n\n@Retention(RUNTIME)\n@interface A {\n    A[] values() default { @A };\n}\n\n@A\nclass Main {\n}\n");
        checkCompile(true, "Cycle3.out", "-XDrawDiagnostics", "Cycle3.java");
    }
}
