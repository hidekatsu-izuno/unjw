// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6486430/T6486430a.java
class Compilefbe8d96cb7efTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6486430");
        fixture("T6486430a.out",
                "T6486430a.java:10:31: compiler.err.cant.select.static.class.from.param.type\n1 error\n");
        fixture("T6486430a.java",
                "\n\n\n\n\n\n\n\nclass T6486430a<T extends Number> {\n    T6486430a<Inner.InnerMost>.Inner.InnerMost x = null;\n    static class Inner<S> {\n        static class InnerMost {\n        }\n    }\n}\n");
        checkCompile(true, "T6486430a.out", "-XDrawDiagnostics", "T6486430a.java");
    }
}
