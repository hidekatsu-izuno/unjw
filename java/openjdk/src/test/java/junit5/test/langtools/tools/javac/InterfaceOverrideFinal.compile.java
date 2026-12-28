// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InterfaceOverrideFinal.java
class Compile8c570be60fcaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InterfaceOverrideFinal.out",
                "InterfaceOverrideFinal.java:8:10: compiler.err.override.meth: (compiler.misc.cant.override: notify(), InterfaceOverrideFinal, notify(), java.lang.Object), final\n1 error\n");
        fixture("InterfaceOverrideFinal.java",
                "\n\n\n\n\n\npublic interface InterfaceOverrideFinal {\n    void notify();\n}\n");
        checkCompile(true, "InterfaceOverrideFinal.out", "-XDrawDiagnostics", "InterfaceOverrideFinal.java");
    }
}
