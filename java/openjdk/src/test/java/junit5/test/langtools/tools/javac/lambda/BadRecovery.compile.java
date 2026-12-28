// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadRecovery.java
class Compile2b1ac90ac5b2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadRecovery.out",
                "BadRecovery.java:17:9: compiler.err.cant.apply.symbol: kindname.method, m, BadRecovery.SAM1, @11, kindname.class, BadRecovery, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.arg.types.in.lambda))\nBadRecovery.java:17:38: compiler.err.cant.resolve.location.args: kindname.method, someMemberOfReceiver, , @60, (compiler.misc.location.1: kindname.variable, receiver, java.lang.Object)\nBadRecovery.java:17:77: compiler.err.cant.resolve.location: kindname.variable, f, , , (compiler.misc.location: kindname.class, BadRecovery, null)\n3 errors\n");
        fixture("BadRecovery.java",
                "\n\n\n\n\n\n\nclass BadRecovery {\n\n    interface SAM1 {\n        void m(Object o);\n    }\n\n    void m(SAM1 m) { };\n\n    void test() {\n        m((receiver, t) -> { receiver.someMemberOfReceiver(()->{ Object x = f; }); });\n    }\n}\n");
        checkCompile(true, "BadRecovery.out", "-XDrawDiagnostics", "BadRecovery.java");
    }
}
