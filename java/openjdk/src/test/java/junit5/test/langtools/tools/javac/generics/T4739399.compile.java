// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/T4739399.java
class Compile28a877190a13Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("T4739399.out",
                "T4739399.java:18:64: compiler.err.type.var.may.not.be.followed.by.other.bounds\n1 error\n");
        fixture("T4739399.java",
                "\n\n\n\n\n\n\n\n\nclass T4739399 {\n    class Crash1 {}\n\n    interface C1GenericInterface {}\n\n    interface C1B1<X> {}\n\n    class Crash1Test<X> {\n        public <M extends C1GenericInterface,N extends M & C1B1<X>> void meth( ) {}\n    }\n}\n");
        checkCompile(true, "T4739399.out", "-XDrawDiagnostics", "T4739399.java");
    }
}
