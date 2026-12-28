// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType13.java
class Compilec51947876e57Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType13.out",
                "TargetType13.java:19:13: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n1 error\n");
        fixture("TargetType13.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType13 {\n\n    interface SAM<E extends Throwable> {\n       void m(Integer x) throws E;\n    }\n\n    static <E extends Throwable> void call(SAM<E> s) throws E { }\n\n    void test() {\n        call(i -> { if (i == 2) throw new Exception(); return; });\n    }\n}\n");
        checkCompile(true, "TargetType13.out", "-XDlambdaInferenceDiags=false", "-XDrawDiagnostics", "TargetType13.java");
    }
}
