// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8238735/T8238735.java
class Compile4f459fe3fc4bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8238735");
        fixture("T8238735.out",
                "T8238735.java:11:43: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: boolean)\n1 error\n");
        fixture("T8238735.java",
                "\n\n\n\n\n\n\nclass T8238735 {\n     public static void meth() {\n        boolean first = true;\n        first = first ? false : (boolean)(() -> false) ;\n    }\n}\n");
        checkCompile(true, "T8238735.out", "-XDrawDiagnostics", "T8238735.java");
    }
}
