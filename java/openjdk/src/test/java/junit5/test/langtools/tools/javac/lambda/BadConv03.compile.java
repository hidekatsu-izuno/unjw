// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadConv03.java
class Compiledeb90b7cbab7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadConv03.out",
                "BadConv03.java:19:11: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf.1: BadConv03.B, (compiler.misc.incompatible.abstracts: kindname.interface, BadConv03.B))\n1 error\n");
        fixture("BadConv03.java",
                "\n\n\n\n\n\n\n\nclass BadConv03 {\n\n    interface A {\n        void a();\n    }\n\n    interface B extends A { //not a SAM (2 non-override equivalent abstracts!)\n        void a(int i);\n    }\n\n    B b = ()-> { };\n}\n");
        checkCompile(true, "BadConv03.out", "-XDrawDiagnostics", "BadConv03.java");
    }
}
