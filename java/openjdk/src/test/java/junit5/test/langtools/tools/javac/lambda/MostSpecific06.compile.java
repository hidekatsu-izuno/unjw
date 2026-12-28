// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific06.java
class Compilec45cd4c3f0ffTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific06.out",
                "MostSpecific06.java:21:9: compiler.err.ref.ambiguous: m, kindname.method, <U>m(MostSpecific06.Predicate<U>,java.util.List<U>,java.util.ArrayList<U>), MostSpecific06, kindname.method, <U>m(MostSpecific06.ExtPredicate<U>,java.util.ArrayList<U>,java.util.List<U>), MostSpecific06\nMostSpecific06.java:22:9: compiler.err.ref.ambiguous: m, kindname.method, <U>m(MostSpecific06.Predicate<U>,java.util.List<U>,java.util.ArrayList<U>), MostSpecific06, kindname.method, <U>m(MostSpecific06.ExtPredicate<U>,java.util.ArrayList<U>,java.util.List<U>), MostSpecific06\nMostSpecific06.java:23:9: compiler.err.ref.ambiguous: m, kindname.method, <U>m(MostSpecific06.Predicate<U>,java.util.List<U>,java.util.ArrayList<U>), MostSpecific06, kindname.method, <U>m(MostSpecific06.ExtPredicate<U>,java.util.ArrayList<U>,java.util.List<U>), MostSpecific06\n3 errors\n");
        fixture("MostSpecific06.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass MostSpecific06 {\n\n    interface Predicate<X> {\n        boolean accept(X x);\n    }\n\n    interface ExtPredicate<X> extends Predicate<X> { }\n\n\n\n    void test(boolean cond, ArrayList<String> als) {\n        m(u -> true, als, als);\n        m((u -> true), als, als);\n        m(cond ? u -> true : u -> false, als, als);\n    }\n\n    <U> U m(Predicate<U> p, List<U> lu, ArrayList<U> au) { return null; }\n\n\n    <U> U m(ExtPredicate<U> ep, ArrayList<U> au, List<U> lu) { return null; }\n}\n");
        checkCompile(true, "MostSpecific06.out", "-XDrawDiagnostics", "MostSpecific06.java");
    }
}
