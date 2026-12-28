// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/5060485/Neg2.java
class Compile6eb33e7d7934Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/5060485");
        fixture("Neg2.out",
                "Neg2.java:9:19: compiler.err.cyclic.inheritance: X\n1 error\n");
        fixture("Neg2.java",
                "\n\n\n\n\n\n\n\npublic class Neg2<X extends X> {\n}\n");
        checkCompile(true, "Neg2.out", "-XDrawDiagnostics", "Neg2.java");
    }
}
