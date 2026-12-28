// OpenJDK 25 compiler fixture: test/langtools/tools/javac/capture/Capture2.java
class Compile736da79a5c07Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/capture");
        fixture("Capture2.out",
                "Capture2.java:17:23: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: compiler.misc.type.captureof: 1, ?, T)\n1 error\n");
        fixture("Capture2.java",
                "\n\n\n\n\n\n\n\n\npackage capture2;\n\nclass R<T extends R<T>> {\n    T f() { return null; }\n    T t;\n\n    void x(R<?> r) {\n        this.t = r.f().t; // this should be an error!\n    }\n}\n");
        checkCompile(true, "Capture2.out", "-XDrawDiagnostics", "Capture2.java");
    }
}
