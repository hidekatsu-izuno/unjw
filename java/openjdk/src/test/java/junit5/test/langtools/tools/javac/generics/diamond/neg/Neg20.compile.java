// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg20.java
class Compile529450837adeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg20.out",
                "Neg20.java:31:28: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg20.Foo), (compiler.misc.diamond.invalid.arg: E, (compiler.misc.diamond: Neg20.Foo))\n1 error\n");
        fixture("Neg20.java",
                "\n\n\n\n\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Target;\n\npublic class Neg20 {\n    static class Foo<E extends B<E>> {\n        public Foo<E> complexMethod(E a) {\n            return this;\n        }\n    }\n\n    static class Goo<@T E> {\n        public Goo<E> complexMethod(E a) {\n            return this;\n        }\n    }\n\n    static class B<V> {\n    }\n\n    @Target(ElementType.TYPE_USE)\n    static @interface T {\n    }\n\n    public static void check() {\n        Foo<?> t4 = new Foo<>() {\n        };\n        Goo<?> g4 = new Goo<>() {\n        };\n    }\n}\n");
        checkCompile(true, "Neg20.out", "Neg20.java", "-XDrawDiagnostics");
    }
}
