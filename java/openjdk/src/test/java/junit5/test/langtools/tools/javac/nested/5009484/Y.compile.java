// OpenJDK 25 compiler fixture: test/langtools/tools/javac/nested/5009484/Y.java
class Compile1433eb29d062Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/nested/5009484");
        fixture("Y.out",
                "Y.java:12:18: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T, Y<T>)\n1 error\n");
        fixture("Y.java",
                "\n\n\n\n\n\n\n\npublic class Y<T> {\n    private T t;\n    class Foo extends Y<Y<T>> {\n        Y<T> y = t;\n    }\n}\n");
        checkCompile(true, "Y.out", "-XDrawDiagnostics", "Y.java");
    }
}
