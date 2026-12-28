// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8023549/T8023549.java
class Compile86feeb876c67Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8023549");
        fixture("T8023549.out",
                "T8023549.java:23:37: compiler.err.invalid.mref: kindname.constructor, (compiler.misc.mref.infer.and.explicit.params)\nT8023549.java:24:12: compiler.err.invalid.mref: kindname.constructor, (compiler.misc.mref.infer.and.explicit.params)\nT8023549.java:25:9: compiler.err.ref.ambiguous: m2, kindname.method, m2(T8023549.Supplier<T8023549.Foo<java.lang.String>>), T8023549, kindname.method, m2(T8023549.ExtSupplier<T8023549.Foo<java.lang.Integer>>), T8023549\nT8023549.java:25:12: compiler.err.invalid.mref: kindname.constructor, (compiler.misc.mref.infer.and.explicit.params)\n4 errors\n");
        fixture("T8023549.java",
                "\n\n\n\n\n\n\npublic class T8023549 {\n    static class Foo<X> { }\n\n    interface Supplier<X> {\n        X make();\n    }\n\n    interface ExtSupplier<X> extends Supplier<X> { }\n\n    void m1(Supplier<Foo<String>> sfs) { }\n\n    void m2(Supplier<Foo<String>> sfs) { }\n    void m2(ExtSupplier<Foo<Integer>> sfs) { }\n\n    void test() {\n        Supplier<Foo<String>> sfs = Foo::<Number>new;\n        m1(Foo::<Number>new);\n        m2(Foo::<Number>new);\n    }\n}\n");
        checkCompile(true, "T8023549.out", "-XDrawDiagnostics", "T8023549.java");
    }
}
