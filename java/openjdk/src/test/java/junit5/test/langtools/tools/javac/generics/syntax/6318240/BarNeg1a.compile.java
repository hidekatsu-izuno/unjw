// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/syntax/6318240/BarNeg1a.java
class Compile3d3fb1a2ad2fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/syntax/6318240");
        fixture("BarNeg1a.out",
                "BarNeg1a.java:9:36: compiler.err.cant.select.static.class.from.param.type\n1 error\n");
        fixture("BarNeg1a.java",
                "\n\n\n\n\n\n\nclass BarNeg1a<T> {\n    Object object = new BarNeg1a<?>.Inner.InnerMost();\n    static class Inner<S> {\n        static class InnerMost {\n        }\n    }\n}\n");
        checkCompile(true, "BarNeg1a.out", "-XDrawDiagnostics", "BarNeg1a.java");
    }
}
