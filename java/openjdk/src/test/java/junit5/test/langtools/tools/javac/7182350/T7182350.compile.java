// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7182350/T7182350.java
class Compile6b6f41a829d0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7182350");
        fixture("T7182350.out",
                "T7182350.java:12:25: compiler.warn.unchecked.meth.invocation.applied: kindname.method, sort, java.util.List<T>,java.util.Comparator<? super T>, java.util.Vector,java.util.Comparator, kindname.class, java.util.Collections\nT7182350.java:12:26: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.Vector, java.util.List<T>\nT7182350.java:12:33: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.Comparator, java.util.Comparator<? super T>\n3 warnings\n");
        fixture("T7182350.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass T7182350 {\n    public static void quicksort(Vector vector, Comparator compare) {\n        Collections.sort(vector,compare);\n    }\n}\n");
        checkCompile(false, "T7182350.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T7182350.java");
    }
}
