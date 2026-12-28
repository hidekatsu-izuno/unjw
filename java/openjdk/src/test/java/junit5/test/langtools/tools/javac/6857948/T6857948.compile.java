// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6857948/T6857948.java
class Compile27780d0fc332Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6857948");
        fixture("T6857948.out",
                "T6857948.java:16:32: compiler.err.cant.resolve.location.args: kindname.method, nosuchfunction, , , (compiler.misc.location: kindname.class, Test, null)\n1 error\n");
        fixture("T6857948.java",
                "\n\n\n\n\n\n\n\n\nclass Foo {\n   Foo(String v) {}\n};\n\nclass Test {\n   public static void meth() {\n      Foo f = new Foo(\"Hello!\",nosuchfunction()) {};\n   }\n}\n");
        checkCompile(true, "T6857948.out", "-XDrawDiagnostics", "T6857948.java");
    }
}
