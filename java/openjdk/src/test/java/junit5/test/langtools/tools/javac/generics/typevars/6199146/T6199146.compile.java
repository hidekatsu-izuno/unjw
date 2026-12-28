// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6199146/T6199146.java
class Compileb202bc57df58Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6199146");
        fixture("T6199146.out",
                "T6199146.java:9:25: compiler.err.types.incompatible: T6199146.I2, T6199146.I1, (compiler.misc.incompatible.diff.ret: getFoo, )\n1 error\n");
        fixture("T6199146.java",
                "\n\n\n\n\n\n\npublic class T6199146 {\n    static class Test2 <T extends I1 & I2> { }\n\n    static interface I1 {\n        int getFoo();\n    }\n\n    static interface I2 {\n        float getFoo();\n    }\n}\n");
        checkCompile(true, "T6199146.out", "-XDrawDiagnostics", "T6199146.java");
    }
}
