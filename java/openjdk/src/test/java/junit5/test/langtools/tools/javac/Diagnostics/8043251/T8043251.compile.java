// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/8043251/T8043251.java
class Compilee6b82dc98cd0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/8043251");
        fixture("T8043251.out",
                "T8043251.java:9:42: compiler.err.cant.apply.symbol.noargs: kindname.method, identity, kindname.interface, java.util.function.Function<T,R>, (compiler.misc.wrong.number.type.args: 1)\n1 error\n");
        fixture("T8043251.java",
                "\n\n\n\n\n\nimport java.util.function.Function;\nclass T8043251 {\n    Function<String, String> f = Function.<String, String>identity();\n}\n");
        checkCompile(true, "T8043251.out", "-XDrawDiagnostics", "T8043251.java");
    }
}
