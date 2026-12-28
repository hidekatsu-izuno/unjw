// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/Multibound1.java
class Compile07102c9d859fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("Multibound1.out",
                "Multibound1.java:16:19: compiler.err.not.within.bounds: Multibound1.D, T\n1 error\n");
        fixture("Multibound1.java",
                "\n\n\n\n\n\n\n\n\npackage Multibound1;\n\ninterface A {}\ninterface B {}\nclass C<T extends A&B> {}\nclass D implements A {}\nclass E extends C<D> {}\n");
        checkCompile(true, "Multibound1.out", "-XDrawDiagnostics", "Multibound1.java");
    }
}
