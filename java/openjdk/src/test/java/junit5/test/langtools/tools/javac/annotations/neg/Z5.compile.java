// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z5.java
class Compilec845f21888f3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z5.out",
                "Z5.java:12:28: compiler.err.cant.extend.intf.annotation\n1 error\n");
        fixture("Z5.java",
                "\n\n\n\n\n\n\n\n\ninterface Foo {}\n\n@interface Colored extends Foo {\n}\n");
        checkCompile(true, "Z5.out", "-XDrawDiagnostics", "Z5.java");
    }
}
