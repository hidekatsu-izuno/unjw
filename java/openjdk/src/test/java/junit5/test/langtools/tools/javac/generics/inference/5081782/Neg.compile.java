// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/5081782/Neg.java
class Compile52a448ac1671Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/5081782");
        fixture("Neg.out",
                "Neg.java:12:14: compiler.err.cant.resolve.location: kindname.class, Can, , , (compiler.misc.location: kindname.class, Neg, null)\nNeg.java:12:18: compiler.err.cant.resolve.location: kindname.class, I, , , (compiler.misc.location: kindname.class, Neg, null)\nNeg.java:12:20: compiler.err.cant.resolve.location: kindname.class, write, , , (compiler.misc.location: kindname.class, Neg, null)\nNeg.java:12:26: compiler.err.cant.resolve.location: kindname.class, a, , , (compiler.misc.location: kindname.class, Neg, null)\nNeg.java:12:28: compiler.err.cant.resolve.location: kindname.class, little, , , (compiler.misc.location: kindname.class, Neg, null)\nNeg.java:12:35: compiler.err.cant.resolve.location: kindname.class, story, , , (compiler.misc.location: kindname.class, Neg, null)\nNeg.java:12:41: compiler.err.cant.resolve.location: kindname.class, here, , , (compiler.misc.location: kindname.class, Neg, null)\n7 errors\n");
        fixture("Neg.java",
                "\n\n\n\n\n\n\n\npublic class Neg {\n    static void m() {}\n    public static void meth() {\n        Neg.<Can,I,write,a,little,story,here>m();\n    }\n}\n");
        checkCompile(true, "Neg.out", "-XDrawDiagnostics", "Neg.java");
    }
}
