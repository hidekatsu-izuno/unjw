// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7086595/T7086595.java
class Compile737ad66921caTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7086595");
        fixture("T7086595.out",
                "T7086595.java:11:12: compiler.err.already.defined: kindname.variable, s, kindname.class, T7086595\nT7086595.java:11:16: compiler.err.cant.resolve.location: kindname.variable, nonExistent, , , (compiler.misc.location: kindname.class, T7086595, null)\nT7086595.java:15:16: compiler.err.already.defined: kindname.variable, s, kindname.method, foo()\nT7086595.java:15:20: compiler.err.cant.resolve.location: kindname.variable, nonExistent, , , (compiler.misc.location: kindname.class, T7086595, null)\nT7086595.java:20:16: compiler.err.already.defined: kindname.variable, s, kindname.method, bar()\nT7086595.java:20:20: compiler.err.cant.resolve.location: kindname.variable, nonExistent, , , (compiler.misc.location: kindname.class, T7086595, null)\nT7086595.java:25:16: compiler.err.already.defined.in.clinit: kindname.variable, s, kindname.instance.init, kindname.class, T7086595\nT7086595.java:25:20: compiler.err.cant.resolve.location: kindname.variable, nonExistent, , , (compiler.misc.location: kindname.class, T7086595, null)\nT7086595.java:30:16: compiler.err.already.defined.in.clinit: kindname.variable, s, kindname.static.init, kindname.class, T7086595\nT7086595.java:30:20: compiler.err.cant.resolve.location: kindname.variable, nonExistent, , , (compiler.misc.location: kindname.class, T7086595, null)\n10 errors\n");
        fixture("T7086595.java",
                "\n\n\n\n\n\n\nclass T7086595 {\n\n    String s = \"x\";\n    String s = nonExistent;\n\n    int foo() {\n        String s = \"x\";\n        String s = nonExistent;\n    }\n\n    static int bar() {\n        String s = \"x\";\n        String s = nonExistent;\n    }\n\n    {\n        String s = \"x\";\n        String s = nonExistent;\n    }\n\n    static {\n        String s = \"x\";\n        String s = nonExistent;\n    }\n}\n");
        checkCompile(true, "T7086595.out", "-XDrawDiagnostics", "T7086595.java");
    }
}
