// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg11.java
class Compile7c01450b4f0eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg11.out",
                "Neg11.java:15:25: compiler.err.cant.resolve.location: kindname.class, UndeclaredName, , , (compiler.misc.location: kindname.class, Neg11, null)\nNeg11.java:16:25: compiler.err.cant.resolve.location: kindname.class, UndeclaredName, , , (compiler.misc.location: kindname.class, Neg11, null)\n2 errors\n");
        fixture("Neg11.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg11 {\n\n    void test() {\n        class Foo<X extends Number> { }\n        Foo<?> f1 = new UndeclaredName<>(); //this is deliberate: aim is to test erroneous path\n        Foo<?> f2 = new UndeclaredName<>() {}; //this is deliberate: aim is to test erroneous path\n    }\n}\n");
        checkCompile(true, "Neg11.out", "Neg11.java", "-XDrawDiagnostics");
    }
}
