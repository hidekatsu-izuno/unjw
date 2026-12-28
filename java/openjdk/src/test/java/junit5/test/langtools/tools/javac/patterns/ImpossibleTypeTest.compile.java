// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/ImpossibleTypeTest.java
class Compile16f0f933fcc2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("ImpossibleTypeTest.out",
                "ImpossibleTypeTest.java:14:13: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Integer, java.lang.String)\nImpossibleTypeTest.java:17:26: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.class, ImpossibleTypeTest, null)\n2 errors\n");
        fixture("ImpossibleTypeTest.java",
                "\n\n\n\n\n\npublic class ImpossibleTypeTest {\n\n    public static void meth() {\n\n        int in = 42;\n        Integer i = 42;\n\n        if (i instanceof String s ) {\n            System.out.println(\"Broken\");\n        }\n        if (i instanceof Undefined u ) {\n            System.out.println(\"Broken\");\n        }\n    }\n}\n");
        checkCompile(true, "ImpossibleTypeTest.out", "-XDrawDiagnostics", "ImpossibleTypeTest.java");
    }
}
