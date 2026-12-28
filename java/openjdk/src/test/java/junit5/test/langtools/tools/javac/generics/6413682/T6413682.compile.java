// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6413682/T6413682.java
class Compile603d78bce5e4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6413682");
        fixture("T6413682.out",
                "T6413682.java:11:2: compiler.err.cannot.create.array.with.type.arguments\n1 error\n");
        fixture("T6413682.java",
                "\n\n\n\n\n\n\npublic class T6413682 {\n    public static void meth() {\n        Object[] text = new\n<Wow,thanks.Mr<List>,and.thanks.Mr<Javac>.Vince>Object[5];\n    }\n}\n");
        checkCompile(true, "T6413682.out", "-XDrawDiagnostics", "T6413682.java");
    }
}
