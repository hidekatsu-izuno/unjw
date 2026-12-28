// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/8016640/T8016640.java
class Compile42797a534badTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/8016640");
        fixture("T8016640.out",
                "T8016640.java:9:39: compiler.err.wrong.number.type.args: 2\n1 error\n");
        fixture("T8016640.java",
                "\n\n\n\n\n\nclass T8016640 {\n    static class Foo<X,Y> { }\n    static class BadFoo<T> extends Foo<T> { }\n    static class SubBadFoo<T> extends BadFoo<T> { }\n}\n");
        checkCompile(true, "T8016640.out", "-XDrawDiagnostics", "T8016640.java");
    }
}
