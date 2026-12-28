// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6270087/T6270087neg.java
class Compile8b22e927a5b8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6270087");
        fixture("T6270087neg.out",
                "T6270087neg.java:13:29: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T6270087neg.Foo<V>, T6270087neg.Foo<U>)\n1 error\n");
        fixture("T6270087neg.java",
                "\n\n\n\n\n\n\nclass T6270087neg {\n\n    static class Foo<X> {}\n\n   <U extends Integer, V extends String> void test2(Foo<V> lv) {\n        Object o = (Foo<U>) lv;\n   }\n}\n");
        checkCompile(true, "T6270087neg.out", "-XDrawDiagnostics", "T6270087neg.java");
    }
}
