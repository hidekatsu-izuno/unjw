// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7151070/T7151070.java
class Compile7c0396154472Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7151070");
        fixture("T7151070.out",
                "T7151070.java:17:24: compiler.err.report.access: T7151070a.PrivateCls, private, T7151070a\n1 error\n");
        fixture("T7151070.java",
                "\n\n\n\n\n\n\nclass T7151070a {\n    private static class PrivateCls { }\n    public static class PublicCls extends PrivateCls { }\n\n    public void m(PrivateCls p) { }\n}\n\nclass T7151070b {\n    public void test(Test<T7151070a.PublicCls> obj, T7151070a outer) {\n        outer.m(obj.get());\n    }\n\n    public static class Test<T> {\n        public T get() {\n            return null;\n        }\n    }\n}\n");
        checkCompile(true, "T7151070.out", "-XDrawDiagnostics", "T7151070.java");
    }
}
