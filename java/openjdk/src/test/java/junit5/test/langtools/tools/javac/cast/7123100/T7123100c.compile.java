// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/7123100/T7123100c.java
class Compile6dcddc0995dbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/7123100");
        fixture("T7123100c.out",
                "T7123100c.java:14:19: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Enum<compiler.misc.type.captureof: 1, ?>, Z\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T7123100c.java",
                "\n\n\n\n\n\n\nclass T7123100c {\n    <E> E m(E e) {\n        return null;\n    }\n\n    <Z> void test(Enum<?> e) {\n        Z z = (Z)m(e);\n    }\n}\n");
        checkCompile(true, "T7123100c.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T7123100c.java");
    }
}
