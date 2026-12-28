// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/ErasureClashCrash.java
class Compilee0ecb31ce79bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("ErasureClashCrash.out",
                "ErasureClashCrash.java:14:16: compiler.err.name.clash.same.erasure.no.override: compareTo, java.lang.Object, ErasureClashCrash, compareTo, ErasureClashCrash, Compar\n1 error\n");
        fixture("ErasureClashCrash.java",
                "\n\n\n\n\n\n\n\n\ninterface Compar<T> {\n    int compareTo(T o);\n}\nabstract class ErasureClashCrash implements Compar<ErasureClashCrash> {\n    public int compareTo(Object o) {\n        return 1;\n    }\n}\n");
        checkCompile(true, "ErasureClashCrash.out", "-XDrawDiagnostics", "ErasureClashCrash.java");
    }
}
