// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific05.java
class Compilefbc6366f94faTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific05.out",
                "MostSpecific05.java:25:11: compiler.err.ref.ambiguous: map, kindname.method, map(MostSpecific05.ObjectConverter<? extends A>), MostSpecific05.MyMapper, kindname.method, map(MostSpecific05.NumberConverter<? extends B>), MostSpecific05.MyMapper\n1 error\n");
        fixture("MostSpecific05.java",
                "\n\n\n\n\n\n\npublic class MostSpecific05 {\n\n    interface ObjectConverter<T extends Object> {\n        T map(Object o);\n    }\n\n    interface NumberConverter<T extends Number> {\n        T map(Object o);\n    }\n\n    static class MyMapper<A extends Object, B extends Number> {\n        void map(ObjectConverter<? extends A> m) { }\n        void map(NumberConverter<? extends B> m) { }\n    }\n\n    public static void meth() {\n        MyMapper<Number, Double> mm = new MyMapper<Number, Double>();\n        mm.map(e->1.0); //ambiguous - implicit\n        mm.map((Object e)->1.0); //ok\n    }\n}\n");
        checkCompile(true, "MostSpecific05.out", "-XDrawDiagnostics", "MostSpecific05.java");
    }
}
