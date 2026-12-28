// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific04.java
class Compile37a643d7b523Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific04.out",
                "MostSpecific04.java:25:11: compiler.err.ref.ambiguous: map, kindname.method, map(MostSpecific04.DoubleMapper<? super E>), MostSpecific04.MyList, kindname.method, map(MostSpecific04.LongMapper<? super E>), MostSpecific04.MyList\n1 error\n");
        fixture("MostSpecific04.java",
                "\n\n\n\n\n\n\npublic class MostSpecific04 {\n\n    interface DoubleMapper<T> {\n        double map(T t);\n    }\n\n    interface LongMapper<T> {\n        long map(T t);\n    }\n\n    static class MyList<E> {\n        void map(DoubleMapper<? super E> m) { }\n        void map(LongMapper<? super E> m) { }\n    }\n\n    public static void meth() {\n        MyList<String> ls = new MyList<String>();\n        ls.map(e->e.length()); //ambiguous - implicit\n        ls.map((String e)->e.length()); //ok\n    }\n}\n");
        checkCompile(true, "MostSpecific04.out", "-XDrawDiagnostics", "MostSpecific04.java");
    }
}
