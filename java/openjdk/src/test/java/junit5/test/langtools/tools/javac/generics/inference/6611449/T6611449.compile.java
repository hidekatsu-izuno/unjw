// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6611449/T6611449.java
class Compileabf2850c5036Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6611449");
        fixture("T6611449.out",
                "T6611449.java:18:9: compiler.err.cant.apply.symbols: kindname.constructor, T6611449, int,{(compiler.misc.inapplicable.method: kindname.constructor, T6611449, <T>T6611449(T), (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: S), (compiler.misc.lower.bounds: java.lang.Integer))),(compiler.misc.inapplicable.method: kindname.constructor, T6611449, <T>T6611449(T,T), (compiler.misc.infer.arg.length.mismatch: T))}\nT6611449.java:19:9: compiler.err.cant.apply.symbols: kindname.constructor, T6611449, int,int,{(compiler.misc.inapplicable.method: kindname.constructor, T6611449, <T>T6611449(T), (compiler.misc.infer.arg.length.mismatch: T)),(compiler.misc.inapplicable.method: kindname.constructor, T6611449, <T>T6611449(T,T), (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: S), (compiler.misc.lower.bounds: java.lang.Integer)))}\nT6611449.java:20:9: compiler.err.cant.apply.symbol: kindname.method, m1, T, int, kindname.class, T6611449<S>, (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: S), (compiler.misc.lower.bounds: java.lang.Integer))\nT6611449.java:21:9: compiler.err.cant.apply.symbol: kindname.method, m2, T,T, int,int, kindname.class, T6611449<S>, (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: S), (compiler.misc.lower.bounds: java.lang.Integer))\n4 errors\n");
        fixture("T6611449.java",
                "\n\n\n\n\n\npublic class T6611449<S> {\n\n    <T extends S> T6611449(T t1) {}\n\n    <T extends S> T6611449(T t1, T t2) {}\n\n    <T extends S> void m1(T t1) {}\n\n    <T extends S> void m2(T t1, T t2) {}\n\n    void test() {\n        new T6611449<S>(1);\n        new T6611449<S>(1, 1); //internal error: lub is erroneously applied to primitive types\n        m1(1);\n        m2(1, 1); //internal error: lub is erroneously applied to primitive types\n    }\n}\n");
        checkCompile(true, "T6611449.out", "-XDrawDiagnostics", "T6611449.java");
    }
}
