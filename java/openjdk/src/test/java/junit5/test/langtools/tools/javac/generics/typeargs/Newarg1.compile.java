// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/Newarg1.java
class Compile2200da1c18d4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("Newarg1.out",
                "Newarg1.java:18:9: compiler.err.cant.apply.symbol: kindname.constructor, T, K, java.lang.String, kindname.class, T<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\n1 error\n");
        fixture("Newarg1.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for constructor\n\nclass T<X> {\n\n    <K> T(K x) {\n    }\n\n    public static void meth() {\n        new <Integer>T<Float>(\"\");\n    }\n}\n");
        checkCompile(true, "Newarg1.out", "-XDrawDiagnostics", "Newarg1.java");
    }
}
