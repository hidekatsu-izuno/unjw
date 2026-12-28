// OpenJDK 25 compiler fixture: test/langtools/tools/javac/analyzer/AnalyzerNotQuiteSpeculative.java
class Compilee9760d86b8c9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/analyzer");
        fixture("AnalyzerNotQuiteSpeculative.out",
                "AnalyzerNotQuiteSpeculative.java:14:16: compiler.warn.diamond.redundant.args\n1 warning\n");
        fixture("AnalyzerNotQuiteSpeculative.java",
                "\n\n\n\n\n\npublic class AnalyzerNotQuiteSpeculative {\n    private void test() {\n        Subclass1 c1 = null;\n        Subclass2 c2 = null;\n        Base b = null;\n\n        t(new C<Base>(c1).set(c2));\n        t(new C<Base>(b).set(c2));\n    }\n\n    public static class Base {}\n    public static class Subclass1 extends Base {}\n    public static class Subclass2 extends Base {}\n    public class C<T extends Base> {\n        public C(T t) {}\n        public C<T> set(T t) { return this; }\n    }\n    <T extends Base> void t(C<? extends Base> l) {}\n}\n");
        checkCompile(false, "AnalyzerNotQuiteSpeculative.out", "-XDfind=diamond", "-XDrawDiagnostics", "AnalyzerNotQuiteSpeculative.java");
    }
}
