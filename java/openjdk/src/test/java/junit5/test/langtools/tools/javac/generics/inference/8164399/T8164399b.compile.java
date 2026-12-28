// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8164399/T8164399b.java
class Compilee0edbe1813beTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8164399");
        fixture("T8164399b.out",
                "T8164399b.java:17:10: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Throwable&java.lang.Runnable\n1 error\n");
        fixture("T8164399b.java",
                "\n\n\n\n\n\nclass T8164399b<X extends Throwable> {\n    <T extends Throwable> void m(Class<? super T> arg) throws T {}\n    <T extends X> void g() throws T {}\n\n    void test() {\n        m(RuntimeException.class); // ok\n        m(Exception.class); // error\n        m(Throwable.class); // ok\n        m(java.io.Serializable.class); // error\n        m(Object.class); // error\n        m(Runnable.class); // error\n        T8164399b<? super Exception> x = null;\n        x.g(); // expected: ok; actual: error\n    }\n}\n");
        checkCompile(true, "T8164399b.out", "-XDrawDiagnostics", "T8164399b.java");
    }
}
