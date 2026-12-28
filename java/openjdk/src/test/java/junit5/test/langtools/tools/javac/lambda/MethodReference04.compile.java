// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference04.java
class Compile3f29449db784Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference04.out",
                "MethodReference04.java:13:16: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\n1 error\n");
        fixture("MethodReference04.java",
                "\n\n\n\n\n\n\n\n\nclass MethodReference04 {\n    void m(Integer i) {}\n\n    Object o = this::m; //fail - not a valid target type\n}\n");
        checkCompile(true, "MethodReference04.out", "-XDrawDiagnostics", "MethodReference04.java");
    }
}
