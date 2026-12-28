// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8043893/T8043893.java
class Compile924b8eb92a04Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8043893");
        fixture("T8043893.out",
                "T8043893.java:35:9: compiler.err.cant.apply.symbol: kindname.method, m_intersection, T8043893<? super Z>, T8043893<T8043893.T2>, kindname.class, T8043893<X>, (compiler.misc.incompatible.upper.bounds: Z, T8043893.T2,T8043893.T1)\nT8043893.java:36:9: compiler.err.cant.apply.symbol: kindname.method, m_intersection, T8043893<? super Z>, T8043893<T8043893.T3>, kindname.class, T8043893<X>, (compiler.misc.incompatible.upper.bounds: Z, T8043893.T3,T8043893.T1)\nT8043893.java:40:9: compiler.err.cant.apply.symbol: kindname.method, m_class, T8043893<? super Z>, T8043893<T8043893.T5>, kindname.class, T8043893<X>, (compiler.misc.incompatible.upper.bounds: Z, T8043893.T5,T8043893.T4)\n3 errors\n");
        fixture("T8043893.java",
                "\n\n\n\n\n\n\n\n\nclass T8043893<X> {\n\n    interface S1<U> { }\n\n    interface S2<U> { }\n\n    interface T0 { }\n\n    interface T1 extends S1<Number>, S2<Number> { }\n\n    interface T2 extends S1<Integer>, S2<Integer> { }\n\n    interface T3 extends S1<Number>, S2<Integer> { }\n\n    interface T4 extends S1<Number> { }\n\n    interface T5 extends S1<Integer> { }\n\n    <Z extends T1> void m_intersection(T8043893<? super Z> a) { }\n\n    <Z extends T4> void m_class(T8043893<? super Z> a) { }\n\n    void test() {\n        //intersection type checks\n        m_intersection(new T8043893<T1>()); //ok in both 7 and 8 - Z = T1\n        m_intersection(new T8043893<T2>()); //ok in 7, fails in 8\n        m_intersection(new T8043893<T3>()); //ok in 7, fails in 8\n        m_intersection(new T8043893<T0>()); //ok in both 7 and 8 - Z = T0 & T1\n        //class type checks\n        m_class(new T8043893<T4>()); //ok in both 7 and 8 - Z = T4\n        m_class(new T8043893<T5>()); //ok in 7, fails in 8\n        m_class(new T8043893<T0>()); //ok in both 7 and 8 - Z = T0 & T4\n    }\n}\n");
        checkCompile(true, "T8043893.out", "-XDrawDiagnostics", "T8043893.java");
    }
}
