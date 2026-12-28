// OpenJDK 25 compiler fixture: test/langtools/tools/javac/QualifiedNew.java
class Compilea496f99d0e87Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("QualifiedNew.out",
                "QualifiedNew.java:14:23: compiler.err.type.found.req: compiler.misc.type.null, (compiler.misc.type.req.ref)\nQualifiedNew.java:15:29: compiler.err.cant.resolve.location: kindname.class, Y, , , (compiler.misc.location: kindname.class, QualifiedNew.Y[], null)\n2 errors\n");
        fixture("QualifiedNew.java",
                "\n\n\n\n\n\n\n\n\nclass QualifiedNew {\n    class Y {}\n    class Z {\n        Y[] a;\n        Object tmp1 = null.new Y();\n        Object tmp2 = a.new Y();\n    }\n}\n");
        checkCompile(true, "QualifiedNew.out", "-XDrawDiagnostics", "QualifiedNew.java");
    }
}
