// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/abstract/T4717181c.java
class Compile37b1d7f0e1daTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/abstract");
        fixture("T4717181c.out",
                "T4717181c.java:15:21: compiler.err.incompatible.diff.ret.same.type: T4717181c.A<java.lang.Integer>, f, java.lang.Integer\n1 error\n");
        fixture("T4717181c.java",
                "\n\n\n\n\n\n\n\n\nclass T4717181c {\n    static abstract class A<T> {\n        abstract void f(T t);\n        abstract int f(Integer t);\n    }\n    static abstract class B extends A<Integer> {}\n}\n");
        checkCompile(true, "T4717181c.out", "-XDrawDiagnostics", "T4717181c.java");
    }
}
