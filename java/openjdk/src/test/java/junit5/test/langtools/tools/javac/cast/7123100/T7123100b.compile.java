// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/7123100/T7123100b.java
class Compilee8cc28a2cf6cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/7123100");
        fixture("T7123100b.out",
                "T7123100b.java:10:18: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Enum<compiler.misc.type.captureof: 1, ?>, Z\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T7123100b.java",
                "\n\n\n\n\n\n\nclass T7123100b {\n    <Z> void test(Enum<?> e) {\n        Z z = (Z)e;\n    }\n}\n");
        checkCompile(true, "T7123100b.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T7123100b.java");
    }
}
