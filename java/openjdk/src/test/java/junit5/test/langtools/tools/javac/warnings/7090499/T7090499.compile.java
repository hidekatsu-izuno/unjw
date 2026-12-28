// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/7090499/T7090499.java
class Compilef8c7b34c188eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/7090499");
        fixture("T7090499.out",
                "T7090499.java:18:5: compiler.warn.raw.class.use: T7090499, T7090499<E>\nT7090499.java:18:22: compiler.warn.raw.class.use: T7090499, T7090499<E>\nT7090499.java:20:10: compiler.warn.raw.class.use: T7090499.A.X, T7090499<E>.A<X>.X\nT7090499.java:21:10: compiler.warn.raw.class.use: T7090499.A.Z, T7090499<E>.A<X>.Z<Y>\nT7090499.java:24:17: compiler.warn.raw.class.use: T7090499.B, T7090499.B<X>\nT7090499.java:26:10: compiler.err.improperly.formed.type.inner.raw.param\nT7090499.java:27:10: compiler.err.improperly.formed.type.inner.raw.param\nT7090499.java:28:18: compiler.warn.raw.class.use: T7090499.B, T7090499.B<X>\nT7090499.java:28:17: compiler.err.improperly.formed.type.inner.raw.param\nT7090499.java:28:11: compiler.warn.raw.class.use: T7090499.B, T7090499.B<X>\nT7090499.java:28:10: compiler.err.improperly.formed.type.inner.raw.param\nT7090499.java:30:32: compiler.warn.raw.class.use: T7090499.B, T7090499.B<X>\nT7090499.java:33:13: compiler.warn.raw.class.use: T7090499.A, T7090499<E>.A<X>\nT7090499.java:33:24: compiler.warn.raw.class.use: T7090499.A, T7090499<E>.A<X>\nT7090499.java:34:20: compiler.warn.raw.class.use: T7090499.A.Z, T7090499<E>.A<X>.Z<Y>\n4 errors\n11 warnings\n");
        fixture("T7090499.java",
                "\n\n\n\n\n\n\n\nclass T7090499<E> {\n\n    static class B<X> {}\n\n    class A<X> {\n        class X {}\n        class Z<Y> {}\n    }\n\n    T7090499 t = new T7090499() { //raw warning (2)\n\n        A.X x1;//raw warning\n        A.Z z1;//raw warning\n\n        T7090499.B<Integer> b1;//ok\n        T7090499.B b2;//raw warning\n\n        A<String>.X x2;//ok\n        A<String>.Z<Integer> z2;//ok\n        A<B>.Z<A<B>> z3;//raw warning (2)\n\n        void test(Object arg1, B arg2) {//raw warning\n            boolean b = arg1 instanceof A;//ok\n            Object a = (A)arg1;//ok\n            A a2 = new A() {};//raw warning (2)\n            a2.new Z() {};//raw warning\n        }\n    };\n}\n");
        checkCompile(true, "T7090499.out", "-XDrawDiagnostics", "-Xlint:rawtypes", "T7090499.java");
    }
}
