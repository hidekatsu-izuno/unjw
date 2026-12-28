// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType26.java
class Compile42b236f68f91Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType26.out",
                "TargetType26.java:16:11: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: Z, (compiler.misc.not.a.functional.intf: java.lang.Object))\n1 error\n");
        fixture("TargetType26.java",
                "\n\n\n\n\n\n\n\nclass TargetType26 {\n    interface SAM {\n       void m();\n    }\n\n    <Z> void call(Z z) { }\n\n    { call(() -> { }); }\n}\n");
        checkCompile(true, "TargetType26.out", "-XDrawDiagnostics", "TargetType26.java");
    }
}
