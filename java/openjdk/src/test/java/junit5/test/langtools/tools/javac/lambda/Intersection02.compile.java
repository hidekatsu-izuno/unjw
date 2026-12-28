// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/Intersection02.java
class Compilea4189e56abcbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("Intersection02.out",
                "Intersection02.java:16:62: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.util.List<java.lang.String>, java.lang.Object&java.util.List<java.lang.String>&java.io.Serializable&Intersection02.P<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("Intersection02.java",
                "\n\n\n\n\n\nimport java.io.Serializable;\nimport java.util.List;\n\nclass Intersection02 {\n\n    interface P<X> { }\n\n    void test(List<String> ls) {\n        Object o1 = (List<String> & Serializable)ls;\n        Object o2 = (List<String> & Serializable & P<String>)ls;\n    }\n}\n");
        checkCompile(true, "Intersection02.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "Intersection02.java");
    }
}
