// OpenJDK 25 compiler fixture: test/langtools/tools/javac/FlatnameClash2.java
class Compilef042efd6f05dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("FlatnameClash2.out",
                "FlatnameClash2.java:32:22: compiler.err.cant.resolve.location: kindname.class, T1$Inner1, , , (compiler.misc.location: kindname.package, tests, null)\nFlatnameClash2.java:28:14: compiler.err.cant.apply.symbol: kindname.method, print, tests.T1.Inner1, tests.T2.Inner2, kindname.class, tests.T1, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: tests.T2.Inner2, tests.T1.Inner1))\n2 errors\n");
        fixture("FlatnameClash2.java",
                "\n\n\n\n\n\n\n\n\npackage tests;\n\nclass T1 {\n    public void print(Inner1 inf) {\n        inf.print();\n    }\n\n    public class Inner1 {\n        public void print() {\n            System.out.println(\"Inner1\");\n        }\n\n    }\n}\n\n\nclass T2 extends T1 {\n    public void print() {\n        super.print(new Inner2());\n    }\n\n    private class Inner2\n        extends tests.T1$Inner1 // ERROR: name not found\n    {\n        public void print() {\n            System.out.println(\"Inner2\");\n        }\n    }\n}\n");
        checkCompile(true, "FlatnameClash2.out", "-XDrawDiagnostics", "FlatnameClash2.java");
    }
}
