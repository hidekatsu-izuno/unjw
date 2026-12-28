// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverridePosition.java
class Compilef7a3277498c8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("OverridePosition.out",
                "OverridePosition.java:17:10: compiler.err.override.weaker.access: (compiler.misc.cant.implement: method(), T4524388.Testa, method(), T4524388.Interface), public\nOverridePosition.java:24:1: compiler.err.override.weaker.access: (compiler.misc.cant.implement: method(), T4524388.A, method(), T4524388.Interface), public\n2 errors\n");
        fixture("OverridePosition.java",
                "\n\n\n\n\n\n\n\n\npackage T4524388;\n\ninterface Interface {\n    void method();\n}\n\nclass Testa implements Interface {\n    void method() {}\n}\n\nclass A {\n    void method() {}\n}\n\nclass B extends A implements Interface {\n}\n");
        checkCompile(true, "OverridePosition.out", "-XDrawDiagnostics", "OverridePosition.java");
    }
}
