// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/6747671/T6747671.java
class Compile7fd16c71d285Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/6747671");
        fixture("T6747671.out",
                "T6747671.java:19:6: compiler.warn.raw.class.use: T6747671.A.X, T6747671<E>.A<X>.X\nT6747671.java:20:6: compiler.warn.raw.class.use: T6747671.A.Z, T6747671<E>.A<X>.Z<Y>\nT6747671.java:23:13: compiler.warn.raw.class.use: T6747671.B, T6747671.B<X>\nT6747671.java:27:14: compiler.warn.raw.class.use: T6747671.B, T6747671.B<X>\nT6747671.java:27:7: compiler.warn.raw.class.use: T6747671.B, T6747671.B<X>\nT6747671.java:29:28: compiler.warn.raw.class.use: T6747671.B, T6747671.B<X>\nT6747671.java:32:9: compiler.warn.raw.class.use: T6747671.A, T6747671<E>.A<X>\nT6747671.java:32:20: compiler.warn.raw.class.use: T6747671.A, T6747671<E>.A<X>\nT6747671.java:33:16: compiler.warn.raw.class.use: T6747671.A.Z, T6747671<E>.A<X>.Z<Y>\nT6747671.java:36:9: compiler.warn.raw.class.use: T6747671.B, T6747671.B<X>\nT6747671.java:36:27: compiler.warn.raw.class.use: T6747671.B, T6747671.B<X>\n11 warnings\n");
        fixture("T6747671.java",
                "\n\n\n\n\n\n\n\nclass T6747671<E> {\n\n    static class B<X> {}\n\n    class A<X> {\n        class X {}\n        class Z<Y> {}\n    }\n\n\n    A.X x1;//raw warning\n    A.Z z1;//raw warning\n\n    T6747671.B<Integer> b1;//ok\n    T6747671.B b2;//raw warning\n\n    A<String>.X x2;//ok\n    A<String>.Z<Integer> z2;//ok\n    A<B>.Z<A<B>> z3;//raw warning (2)\n\n    void test(Object arg1, B arg2) {//raw warning\n        boolean b = arg1 instanceof A;//ok\n        Object a = (A)arg1;//ok\n        A a2 = new A() {};//raw warning (2)\n        a2.new Z() {};//raw warning\n    }\n\n    @TA B @TA[] arr = new @TA B @TA [0];//JDK-8022567: raw warning (2)\n    //todo: 8057688 type annotations in type argument position are lost\n    Class<B[]> classes1;//no warning\n    Class<B>[] classes2;//no warning\n\n    @java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE)\n    @interface TA { }\n}\n");
        checkCompile(false, "T6747671.out", "-XDrawDiagnostics", "-Xlint:rawtypes", "T6747671.java");
    }
}
