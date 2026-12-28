// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg22.java
class Compilef86b066f9b9fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg22.out",
                "Neg22.java:19:16: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg22.Box), (compiler.misc.diamond.invalid.arg: Neg22.Outer<java.lang.Object&java.io.Serializable&java.lang.Runnable>.Inner<java.lang.Object>, (compiler.misc.diamond: Neg22.Box))\n1 error\n");
        fixture("Neg22.java",
                "\n\n\n\n\n\n\npublic class Neg22  {\n\n    class Outer<X extends Runnable & java.io.Serializable> {\n        class Inner<Y> { }\n    }\n\n    class Box<Z> {\n        Box(Z z) { }\n    }\n\n    {\n        new Box<>(new Outer<>().new Inner<>()) { };\n    }\n}\n");
        checkCompile(true, "Neg22.out", "Neg22.java", "-XDrawDiagnostics");
    }
}
