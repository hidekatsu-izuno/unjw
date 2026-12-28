// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6486430/T6486430.java
class Compile7b39e45736e7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6486430");
        fixture("T6486430.out",
                "T6486430.java:10:16: compiler.err.cant.select.static.class.from.param.type\n1 error\n");
        fixture("T6486430.java",
                "\n\n\n\n\n\n\n\nclass T6486430<T extends Number> {\n    T6486430<?>.Inner.InnerMost x = null;\n    static class Inner<S> {\n        static class InnerMost {\n        }\n    }\n}\n");
        checkCompile(true, "T6486430.out", "-XDrawDiagnostics", "T6486430.java");
    }
}
