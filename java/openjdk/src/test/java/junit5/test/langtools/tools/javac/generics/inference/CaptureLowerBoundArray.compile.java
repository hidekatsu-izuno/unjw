// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/CaptureLowerBoundArray.java
class Compile0440b54b1d7dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("CaptureLowerBoundArray.out",
                "CaptureLowerBoundArray.java:18:30: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Exception, compiler.misc.type.captureof: 1, ? extends java.lang.Exception)\n1 error\n");
        fixture("CaptureLowerBoundArray.java",
                "\n\n\n\n\n\n\n\nclass CaptureLowerBoundArray {\n\n    interface I<T> {\n        T[] getArray();\n    }\n\n    <T> T[] m(T[] arg) { return null; }\n\n    void test(I<? extends Exception> i) {\n        m(i.getArray())[0] = new Exception();\n    }\n\n\n}\n");
        checkCompile(true, "CaptureLowerBoundArray.out", "-XDrawDiagnostics", "CaptureLowerBoundArray.java");
    }
}
