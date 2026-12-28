// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType06.java
class Compile33b709c2e411Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType06.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass TargetType06 {\n\n    class Foo {\n        Foo getFoo() { return null; }\n    }\n\n    interface Function<A,R> {\n        R invoke(A a);\n    }\n\n    static <B> List<B> map(Function<B, B> function) { return null; }\n\n    void test() {\n        List<Foo> l = map(foo -> foo.getFoo());\n    }\n}\n");
        checkCompile(false, null, "TargetType06.java");
    }
}
