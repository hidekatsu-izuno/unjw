// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/8141343/T8141343.java
class Compile9d1597395051Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/8141343");
        fixture("T8141343.out",
                "T8141343.java:22:45: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Exception&T8141343.Foo<? extends java.lang.Exception&T8141343.Foo<?>>, T8141343.Foo<java.lang.Integer>)\n1 error\n");
        fixture("T8141343.java",
                "\n\n\n\n\n\n\nclass T8141343 {\n    interface Foo<X> { }\n\n    static class A extends Exception implements Foo<A> { }\n    static class B extends Exception implements Foo<B> { }\n\n    void test(boolean cond) {\n        try {\n            if (cond) {\n                throw new A();\n            } else {\n                throw new B();\n            }\n        } catch (A | B ex) {\n            Foo<Integer> fa = (Foo<Integer>)ex;\n        }\n    }\n}\n");
        checkCompile(true, "T8141343.out", "-XDrawDiagnostics", "T8141343.java");
    }
}
