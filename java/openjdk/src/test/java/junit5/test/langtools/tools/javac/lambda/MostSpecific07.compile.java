// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific07.java
class Compile00698dca6a50Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific07.out",
                "MostSpecific07.java:23:9: compiler.err.ref.ambiguous: m, kindname.method, <U,V>m(MostSpecific07.Predicate<U,V>,java.util.List<U>,java.util.ArrayList<U>,V), MostSpecific07, kindname.method, <U,V>m(MostSpecific07.ExtPredicate<U,V>,java.util.ArrayList<U>,java.util.List<U>,V), MostSpecific07\nMostSpecific07.java:24:9: compiler.err.ref.ambiguous: m, kindname.method, <U,V>m(MostSpecific07.Predicate<U,V>,java.util.List<U>,java.util.ArrayList<U>,V), MostSpecific07, kindname.method, <U,V>m(MostSpecific07.ExtPredicate<U,V>,java.util.ArrayList<U>,java.util.List<U>,V), MostSpecific07\nMostSpecific07.java:25:9: compiler.err.ref.ambiguous: m, kindname.method, <U,V>m(MostSpecific07.Predicate<U,V>,java.util.List<U>,java.util.ArrayList<U>,V), MostSpecific07, kindname.method, <U,V>m(MostSpecific07.ExtPredicate<U,V>,java.util.ArrayList<U>,java.util.List<U>,V), MostSpecific07\n3 errors\n");
        fixture("MostSpecific07.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass MostSpecific07 {\n\n    interface Predicate<X, Y> {\n        Y accept(X x);\n    }\n\n    interface VoidMapper {\n        void accept();\n    }\n\n    interface ExtPredicate<X, Y> extends Predicate<X, Y> { }\n\n    void test(boolean cond, ArrayList<String> als, VoidMapper vm) {\n        m(u -> ()->{}, als, als, vm);\n        m((u -> ()->{}), als, als, vm);\n        m(cond ? u -> ()->{} : u -> ()->{}, als, als, vm);\n    }\n\n    <U, V> U m(Predicate<U, V> p, List<U> lu, ArrayList<U> au, V v) { return null; }\n\n    <U, V> U m(ExtPredicate<U, V> ep, ArrayList<U> au, List<U> lu, V v) { return null; }\n}\n");
        checkCompile(true, "MostSpecific07.out", "-XDrawDiagnostics", "MostSpecific07.java");
    }
}
