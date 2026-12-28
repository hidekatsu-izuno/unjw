// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/VarargsOverride.java
class Compileb9103c3d6762Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs");
        fixture("VarargsOverride.java",
                "\n\n\n\n\n\n\n\n\n\npackage varargs.override;\n\nclass A {\n    void f(Object[] o) {}\n}\n\nclass B extends A {\n    void f(Object... o) {}\n}\n");
        fixture("VarargsOverride.out",
                "VarargsOverride.java:18:10: compiler.warn.override.varargs.missing: (compiler.misc.varargs.override: f(java.lang.Object...), varargs.override.B, f(java.lang.Object[]), varargs.override.A)\n1 warning\n");
        checkCompile(false, null, "VarargsOverride.java");
        checkCompile(false, "VarargsOverride.out", "-XDrawDiagnostics", "-Xlint", "VarargsOverride.java");
    }
}
