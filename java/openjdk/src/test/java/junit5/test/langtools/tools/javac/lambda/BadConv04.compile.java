// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadConv04.java
class Compile21c933b14947Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadConv04.out",
                "BadConv04.java:19:5: compiler.err.types.incompatible: BadConv04.I2, BadConv04.I1, (compiler.misc.incompatible.diff.ret: m, )\nBadConv04.java:21:13: compiler.err.prob.found.req: (compiler.misc.incompatible.descs.in.functional.intf: kindname.interface, BadConv04.SAM,{(compiler.misc.descriptor: m, , long, ),(compiler.misc.descriptor: m, , int, )})\n2 errors\n");
        fixture("BadConv04.java",
                "\n\n\n\n\n\n\n\nclass BadConv04 {\n\n    interface I1 {\n        int m();\n    }\n\n    interface I2 {\n        long m();\n    }\n\n    interface SAM extends I1, I2 {}\n\n    SAM s = ()-> { };\n}\n");
        checkCompile(true, "BadConv04.out", "-XDrawDiagnostics", "BadConv04.java");
    }
}
