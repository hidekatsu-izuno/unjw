// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference38.java
class Compile7a8df79450feTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference38.out",
                "MethodReference38.java:24:18: compiler.err.abstract.cant.be.instantiated: MethodReference38.A\nMethodReference38.java:25:18: compiler.err.abstract.cant.be.instantiated: MethodReference38.I\nMethodReference38.java:26:18: compiler.err.abstract.cant.be.instantiated: MethodReference38.AC\nMethodReference38.java:27:18: compiler.err.enum.cant.be.instantiated\n4 errors\n");
        fixture("MethodReference38.java",
                "\n\n\n\n\n\n\n\nclass MethodReference38 {\n\n    interface SAM<R> {\n        R invoke();\n    }\n\n    @interface A { }\n\n    interface I { }\n\n    static abstract class AC { }\n\n    enum E { }\n\n    void test() {\n        SAM s1 = A::new;\n        SAM s2 = I::new;\n        SAM s3 = AC::new;\n        SAM s4 = E::new;\n    }\n}\n");
        checkCompile(true, "MethodReference38.out", "-XDrawDiagnostics", "MethodReference38.java");
    }
}
