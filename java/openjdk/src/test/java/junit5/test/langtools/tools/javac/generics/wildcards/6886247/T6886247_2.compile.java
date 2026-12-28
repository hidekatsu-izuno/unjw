// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/6886247/T6886247_2.java
class Compilefe57248c6745Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/6886247");
        fixture("T6886247_2.out",
                "T6886247_2.java:12:28: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: compiler.misc.type.captureof: 1, ?, E)\n1 error\n");
        fixture("T6886247_2.java",
                "\n\n\n\n\n\n\n\nclass Outer<E> {\n\n   public void method(Outer<?>.Inner inner) {\n       E entry = inner.getE();\n   }\n\n   class Inner {\n       E getE() {return null;}\n   }\n}\n");
        checkCompile(true, "T6886247_2.out", "-XDrawDiagnostics", "T6886247_2.java");
    }
}
