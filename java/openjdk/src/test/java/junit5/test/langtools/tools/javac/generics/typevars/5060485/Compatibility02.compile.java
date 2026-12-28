// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/5060485/Compatibility02.java
class Compile0dc147488dcdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/5060485");
        fixture("Compatibility02.out",
                "Compatibility.java:13:35: compiler.err.not.within.bounds: Test.Y, T\n1 error\n");
        fixture("Compatibility.java",
                "\n\n\n\n\n\n\n\nclass NumberList<T extends Number> {}\n\nclass Test<Y extends Number> {\n    static class Y {}\n    class Y1<S extends NumberList<Y>> {}\n}\n");
        checkCompile(true, "Compatibility02.out", "-XDrawDiagnostics", "Compatibility.java");
    }
}
