// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6491592/T6491592.java
class Compileb826d4be46e0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6491592");
        fixture("T6491592.out",
                "T6491592.java:12:11: compiler.err.operator.cant.be.applied.1: +, java.lang.Object, compiler.misc.type.null\n1 error\n");
        fixture("T6491592.java",
                "\n\n\n\n\n\n\n\npublic class T6491592 {\n    public static void meth() {\n        Object o = null;\n        o += null;\n    }\n}\n");
        checkCompile(true, "T6491592.out", "-XDrawDiagnostics", "T6491592.java");
    }
}
