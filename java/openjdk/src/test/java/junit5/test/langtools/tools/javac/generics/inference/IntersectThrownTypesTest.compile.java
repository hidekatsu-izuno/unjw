// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/IntersectThrownTypesTest.java
class Compiledfd9b2f3acf7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("IntersectThrownTypesTest.out",
                "IntersectThrownTypesTest.java:21:14: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.IOException\nIntersectThrownTypesTest.java:25:14: compiler.err.unreported.exception.need.to.catch.or.throw: java.io.IOException\n2 errors\n");
        fixture("IntersectThrownTypesTest.java",
                "\n\n\n\n\n\n\npublic class IntersectThrownTypesTest {\n\n    interface S1 {\n        <K extends Exception> void run(Class<K> clazz) throws K;\n    }\n\n    interface S2 {\n        <K extends Exception> void run(Class<K> clazz) throws K;\n    }\n\n    interface S extends S1, S2 {}\n\n    public void foo(S1 s) {\n        s.run(java.io.IOException.class);\n    }\n\n    public void foo(S s) {\n        s.run(java.io.IOException.class);\n    }\n\n}\n");
        checkCompile(true, "IntersectThrownTypesTest.out", "-XDrawDiagnostics", "IntersectThrownTypesTest.java");
    }
}
