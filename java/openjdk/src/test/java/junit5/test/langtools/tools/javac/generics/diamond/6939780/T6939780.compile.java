// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/6939780/T6939780.java
class Compileb1cd604270d2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/6939780");
        fixture("T6939780_8.out",
                "T6939780.java:21:33: compiler.warn.diamond.redundant.args\nT6939780.java:22:28: compiler.warn.diamond.redundant.args\nT6939780.java:30:19: compiler.warn.diamond.redundant.args\nT6939780.java:31:19: compiler.warn.diamond.redundant.args\n4 warnings\n");
        fixture("T6939780.java",
                "\n\n\n\n\n\n\n\n\n\n\n\nclass T6939780 {\n\n    static class Foo<X extends Number> {\n        Foo() {}\n        Foo(X x) {}\n    }\n\n    void testAssign() {\n        Foo<Number> f1 = new Foo<Number>(1);\n        Foo<?> f2 = new Foo<Number>();\n        Foo<?> f3 = new Foo<Integer>();\n        Foo<Number> f4 = new Foo<Number>(1) {};\n        Foo<?> f5 = new Foo<Number>() {};\n        Foo<?> f6 = new Foo<Integer>() {};\n    }\n\n    void testMethod() {\n        gn(new Foo<Number>(1));\n        gw(new Foo<Number>());\n        gw(new Foo<Integer>());\n        gn(new Foo<Number>(1) {});\n        gw(new Foo<Number>() {});\n        gw(new Foo<Integer>() {});\n    }\n\n    void gw(Foo<?> fw) { }\n    void gn(Foo<Number> fn) { }\n\n    static class Foo2<X> {\n        X copy(X t) {\n            return t;\n        }\n    }\n\n    void testReciever() {\n        Number s = new Foo2<Number>().copy(0);\n    }\n\n}\n");
        fixture("T6939780_9.out",
                "T6939780.java:21:33: compiler.warn.diamond.redundant.args\nT6939780.java:22:28: compiler.warn.diamond.redundant.args\nT6939780.java:24:33: compiler.warn.diamond.redundant.args\nT6939780.java:25:28: compiler.warn.diamond.redundant.args\nT6939780.java:30:19: compiler.warn.diamond.redundant.args\nT6939780.java:31:19: compiler.warn.diamond.redundant.args\nT6939780.java:33:19: compiler.warn.diamond.redundant.args\nT6939780.java:34:19: compiler.warn.diamond.redundant.args\n8 warnings\n");
        checkCompile(false, "T6939780_8.out", "--release", "8", "T6939780.java", "-XDrawDiagnostics", "-XDfind=diamond", "-Xlint:-options");
        checkCompile(false, "T6939780_9.out", "T6939780.java", "-XDrawDiagnostics", "-XDfind=diamond");
    }
}
