// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/syntax/6318240/BarNeg2a.java
class Compile63e66d25a515Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/syntax/6318240");
        fixture("BarNeg2a.out",
                "BarNeg2a.java:9:60: compiler.err.cant.select.static.class.from.param.type\n1 error\n");
        fixture("BarNeg2a.java",
                "\n\n\n\n\n\n\nclass BarNeg2a<T> {\n    BarNeg2a.Inner.InnerMost object = new BarNeg2a.Inner<?>.InnerMost();\n    static class Inner<S> {\n        static class InnerMost {\n        }\n    }\n}\n");
        checkCompile(true, "BarNeg2a.out", "-XDrawDiagnostics", "BarNeg2a.java");
    }
}
