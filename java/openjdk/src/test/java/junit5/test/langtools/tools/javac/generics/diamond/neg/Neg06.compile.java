// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg06.java
class Compile4649f8da9026Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg06.out",
                "Neg06.java:18:36: compiler.err.prob.found.req: (compiler.misc.cant.apply.diamond.1: (compiler.misc.diamond: Neg06.IFoo), (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.upper.bounds: java.lang.Number)))\nNeg06.java:19:37: compiler.err.prob.found.req: (compiler.misc.cant.apply.diamond.1: (compiler.misc.diamond: Neg06.CFoo), (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.upper.bounds: java.lang.Number)))\nNeg06.java:20:37: compiler.err.prob.found.req: (compiler.misc.cant.apply.diamond.1: (compiler.misc.diamond: Neg06.CFoo), (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.upper.bounds: java.lang.Number)))\n3 errors\n");
        fixture("Neg06.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg06 {\n   interface ISuperFoo<X> {}\n   interface IFoo<X extends Number> extends ISuperFoo<X> {}\n\n   static class CSuperFoo<X> {}\n   static class CFoo<X extends Number> extends CSuperFoo<X> {}\n\n   ISuperFoo<String> isf = new IFoo<>() {};\n   CSuperFoo<String> csf1 = new CFoo<>();\n   CSuperFoo<String> csf2 = new CFoo<>() {};\n}\n");
        checkCompile(true, "Neg06.out", "Neg06.java", "-XDrawDiagnostics");
    }
}
