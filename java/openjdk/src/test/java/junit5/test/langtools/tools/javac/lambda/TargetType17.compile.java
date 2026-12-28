// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType17.java
class Compile59a810e06526Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType17.out",
                "TargetType17.java:14:21: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: byte)\nTargetType17.java:15:23: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: short)\nTargetType17.java:16:19: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: int)\nTargetType17.java:17:21: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: long)\nTargetType17.java:18:23: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: float)\nTargetType17.java:19:25: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: double)\nTargetType17.java:20:21: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: char)\nTargetType17.java:21:27: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: boolean)\n8 errors\n");
        fixture("TargetType17.java",
                "\n\n\n\n\n\n\n\nclass TargetType17 {\n    interface SAM<X> {\n        boolean m(X x);\n    }\n\n    byte b = (byte) ()-> true;\n    short s = (short) ()-> 1;\n    int i = (int) ()-> 1;\n    long l = (long) ()-> 1L;\n    float f = (float) ()-> 1.0F;\n    double d = (double) ()-> 1.0;\n    char c = (char) ()-> 'c';\n    boolean z = (boolean) ()-> true;\n}\n");
        checkCompile(true, "TargetType17.out", "-XDrawDiagnostics", "TargetType17.java");
    }
}
