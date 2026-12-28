// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/6400189/T6400189a.java
class Compile29ccc34b4f5aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks/6400189");
        fixture("T6400189a.out",
                "T6400189a.java:14:35: compiler.warn.unchecked.call.mbr.of.raw.type: <T>getAnnotation(java.lang.Class<T>), java.lang.reflect.Constructor\nT6400189a.java:14:35: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.annotation.Annotation, java.lang.annotation.Documented)\n1 error\n1 warning\n");
        fixture("T6400189a.java",
                "\n\n\n\n\n\n\n\nimport java.lang.reflect.Constructor;\nimport java.lang.annotation.Documented;\n\nclass T6400189a {\n    Constructor c = null;\n    Documented d = c.getAnnotation(Documented.class);\n}\n");
        checkCompile(true, "T6400189a.out", "T6400189a.java", "-Xlint:unchecked", "-XDrawDiagnostics");
    }
}
