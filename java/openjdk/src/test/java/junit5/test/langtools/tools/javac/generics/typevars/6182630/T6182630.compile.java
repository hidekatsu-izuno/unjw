// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/6182630/T6182630.java
class Compilef3fae09b59e9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/6182630");
        fixture("T6182630.out",
                "T6182630.java:16:10: compiler.warn.unchecked.assign.to.var: x, T6182630.Foo\nT6182630.java:17:12: compiler.warn.unchecked.call.mbr.of.raw.type: m(X), T6182630.Foo\nT6182630.java:18:12: compiler.warn.unchecked.call.mbr.of.raw.type: m(X), T6182630.Foo\nT6182630.java:19:10: compiler.warn.unchecked.assign.to.var: x, T6182630.Foo\nT6182630.java:20:12: compiler.warn.unchecked.call.mbr.of.raw.type: m(X), T6182630.Foo\nT6182630.java:21:12: compiler.warn.unchecked.call.mbr.of.raw.type: m(X), T6182630.Foo\n6 warnings\n");
        fixture("T6182630.java",
                "\n\n\n\n\n\n\n\npublic class T6182630 {\n    static class Foo<X> {\n        public X x;\n        public void m(X x) { }\n    }\n    interface Bar {}\n    <T extends Foo, S extends Foo & Bar> void test1(T t, S s) {\n        t.x = \"BAD\";\n        t.m(\"BAD\");\n        t.m(t.x);\n        s.x = \"BAD\";\n        s.m(\"BAD\");\n        s.m(s.x);\n    }\n}\n");
        checkCompile(false, "T6182630.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T6182630.java");
    }
}
