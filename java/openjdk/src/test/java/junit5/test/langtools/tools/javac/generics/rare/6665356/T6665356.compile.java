// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/6665356/T6665356.java
class Compilebcb90c12063aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare/6665356");
        fixture("T6665356.out",
                "T6665356.java:17:37: compiler.err.improperly.formed.type.param.missing\nT6665356.java:18:40: compiler.err.improperly.formed.type.inner.raw.param\nT6665356.java:26:22: compiler.err.improperly.formed.type.param.missing\nT6665356.java:27:25: compiler.err.improperly.formed.type.inner.raw.param\n4 errors\n");
        fixture("T6665356.java",
                "\n\n\n\n\n\n\n\nclass T6665356 {\n    class Outer<S> {\n        class Inner<T> {}\n    }\n\n    void test1() {\n        boolean b;\n        b = null instanceof Outer.Inner;\n        b = null instanceof Outer<?>.Inner;\n        b = null instanceof Outer.Inner<?>;\n        b = null instanceof Outer<?>.Inner<?>;\n    }\n\n    void test2() {\n        boolean b;\n        Object o;\n        o = (Outer.Inner)null;\n        o = (Outer<?>.Inner)null;\n        o = (Outer.Inner<?>)null;\n        o = (Outer<?>.Inner<?>)null;\n    }\n}\n");
        checkCompile(true, "T6665356.out", "-XDrawDiagnostics", "T6665356.java");
    }
}
