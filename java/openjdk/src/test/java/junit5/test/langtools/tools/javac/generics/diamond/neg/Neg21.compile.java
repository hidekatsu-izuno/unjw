// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg21.java
class Compilef6fc3c2172bcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg21.out",
                "Neg21.java:13:9: compiler.err.enclosing.class.type.non.denotable: Neg21<java.lang.Object&java.io.Serializable&java.lang.Cloneable>\nNeg21.java:13:28: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg21.A), (compiler.misc.diamond.invalid.arg: java.lang.Object&java.io.Serializable&java.lang.Cloneable, (compiler.misc.diamond: Neg21.A))\n2 errors\n");
        fixture("Neg21.java",
                "\n\n\n\n\n\n\npublic class Neg21 <T extends java.io.Serializable & Cloneable> {\n\n    class A <X>{}\n\n    public void foo(){\n        new Neg21<>().new A<>(){} ;\n    }\n}\n");
        checkCompile(true, "Neg21.out", "Neg21.java", "-XDrawDiagnostics");
    }
}
