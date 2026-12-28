// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/4916620/T4916620.java
class Compile47a016a6f4d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/4916620");
        fixture("T4916620.out",
                "T4916620.java:17:33: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), T4916620.BB<compiler.misc.type.captureof: 1, ? extends java.lang.Number,compiler.misc.type.captureof: 2, ? super java.lang.Integer>, T4916620.BD<java.lang.Number>\n1 warning\n");
        fixture("T4916620.java",
                "\n\n\n\n\n\n\n\n\npublic class T4916620 {\n    static class BB<T, S> { }\n    static class BD<T> extends BB<T, T> { }\n\n    void f() {\n        BD<Number> bd = new BD<Number>();\n        BB<? extends Number, ? super Integer> bb = bd;\n        Object o = (BD<Number>) bb;\n    }\n}\n");
        checkCompile(false, "T4916620.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T4916620.java");
        checkCompile(false, null, "-Xlint:unchecked", "T4916620.java");
    }
}
