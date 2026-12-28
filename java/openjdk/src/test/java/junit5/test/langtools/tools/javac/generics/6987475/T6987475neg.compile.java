// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6987475/T6987475neg.java
class Compile5f796174c347Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6987475");
        fixture("T6987475neg.out",
                "T6987475neg.java:27:12: compiler.err.does.not.override.abstract: T6987475neg.Impl1, go(java.lang.String), T6987475neg.Sub\nT6987475neg.java:28:12: compiler.err.does.not.override.abstract: T6987475neg.Impl2, go(java.lang.String), T6987475neg.SubReverse\n2 errors\n");
        fixture("T6987475neg.java",
                "\n\n\n\n\n\n\n\nclass T6987475neg {\n    static abstract class Base<A> {\n        public void go(String s) { }\n        public abstract void go(A a);\n    }\n\n    static abstract class BaseReverse<A> {\n        public abstract void go(A a);\n        public void go(String s) { }\n    }\n\n    static abstract class Sub<A> extends Base<A> {\n        public abstract void go(A a);\n    }\n    static abstract class SubReverse<A> extends BaseReverse<A> {\n        public abstract void go(A a);\n    }\n\n    static class Impl1 extends Sub<String> { }\n    static class Impl2 extends SubReverse<String> { }\n}\n");
        checkCompile(true, "T6987475neg.out", "-XDrawDiagnostics", "T6987475neg.java");
    }
}
