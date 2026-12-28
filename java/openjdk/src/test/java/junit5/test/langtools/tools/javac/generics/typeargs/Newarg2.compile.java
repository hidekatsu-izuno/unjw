// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/Newarg2.java
class Compile2a0fc52f4428Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("Newarg2.out",
                "Newarg2.java:19:17: compiler.err.cant.apply.symbol: kindname.constructor, U, B, java.lang.String, kindname.class, T.U<Y>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\n1 error\n");
        fixture("Newarg2.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for inner constructor\n\nclass T {\n\n    class U<Y> extends T {\n        <B> U(B b) {}\n    }\n\n    public static void meth() {\n        new T().new <Integer>U<Integer>(\"\");\n    }\n}\n");
        checkCompile(true, "Newarg2.out", "-XDrawDiagnostics", "Newarg2.java");
    }
}
