// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/7123100/T7123100d.java
class Compile92d192f2846cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/7123100");
        fixture("T7123100d.out",
                "T7123100d.java:14:19: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), compiler.misc.type.captureof: 1, ?, Z\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T7123100d.java",
                "\n\n\n\n\n\n\nclass T7123100d {\n    <E extends Enum<E>> E m(Enum<E> e) {\n        return null;\n    }\n\n    <Z> void test(Enum<?> e) {\n        Z z = (Z)m(e);\n    }\n}\n");
        checkCompile(true, "T7123100d.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T7123100d.java");
    }
}
