// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/7123100/T7123100a.java
class Compile5fb9536b84aeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/7123100");
        fixture("T7123100a.out",
                "T7123100a.java:14:19: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), E, Z\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T7123100a.java",
                "\n\n\n\n\n\n\nclass T7123100a {\n    <E extends Enum<E>> E m() {\n        return null;\n    }\n\n    <Z> void test() {\n        Z z = (Z)m();\n    }\n}\n");
        checkCompile(true, "T7123100a.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T7123100a.java");
    }
}
