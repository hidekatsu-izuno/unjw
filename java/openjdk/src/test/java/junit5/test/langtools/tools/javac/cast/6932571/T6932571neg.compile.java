// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6932571/T6932571neg.java
class Compileb68fbb2a7856Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6932571");
        fixture("T6932571neg.out",
                "T6932571neg.java:16:19: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T6932571neg.S, G)\n1 error\n");
        fixture("T6932571neg.java",
                "\n\n\n\n\n\n\nclass T6932571neg {\n    interface I<T>{ }\n    interface I1 extends I<String> {}\n    static class Y implements I<String> {}\n    final static class S implements I<String> {}\n\n    <G extends I<G>> void test() {\n        S s = new S();\n        G g = (G) s;\n    }\n}\n");
        checkCompile(true, "T6932571neg.out", "-XDrawDiagnostics", "T6932571neg.java");
    }
}
