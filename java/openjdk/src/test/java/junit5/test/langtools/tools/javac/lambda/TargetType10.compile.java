// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType10.java
class Compilecaa041b3ebcfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType10.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType10 {\n    interface Function<A,R> {\n        R apply(A a);\n    }\n\n    static class Test {\n        <A,B,C> Function<A,C> compose(Function<B,C> g, Function<A,? extends B> f) { return null; }\n        { compose(x ->  \"a\" + x, x -> x + \"b\"); }\n    }\n}\n");
        checkCompile(false, null, "TargetType10.java");
    }
}
