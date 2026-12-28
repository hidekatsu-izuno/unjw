// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType49.java
class Compileac3db7831353Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType49.out",
                "TargetType49.java:15:12: compiler.err.override.weaker.access: (compiler.misc.cant.implement: clone(), java.lang.Object, clone(), TargetType49.F), public\nTargetType49.java:16:12: compiler.err.override.weaker.access: (compiler.misc.cant.implement: clone(), java.lang.Object, clone(), TargetType49.F), public\n2 errors\n");
        fixture("TargetType49.java",
                "\n\n\n\n\n\n\nclass TargetType49 {\n\n    interface F {\n        default Object clone() { return null; }\n        void m();\n    }\n\n    F f1 = ()->{};\n    F f2 = this::g;\n\n    void g() { }\n}\n");
        checkCompile(true, "TargetType49.out", "-XDrawDiagnostics", "TargetType49.java");
    }
}
