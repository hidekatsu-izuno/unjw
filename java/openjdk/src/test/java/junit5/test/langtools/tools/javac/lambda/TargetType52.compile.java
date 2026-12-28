// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType52.java
class Compilea2677f57771aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType52.out",
                "TargetType52.java:17:9: compiler.err.cant.apply.symbol: kindname.method, m, TargetType52.FI<? extends java.lang.CharSequence,? extends java.util.ArrayList<? extends java.lang.CharSequence>>, @11, kindname.class, TargetType52, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.no.suitable.functional.intf.inst: TargetType52.FI<java.lang.CharSequence,java.util.ArrayList<? extends java.lang.CharSequence>>))\n1 error\n");
        fixture("TargetType52.java",
                "\n\n\n\n\n\n\nclass TargetType52 {\n\n    interface FI<T extends CharSequence, V extends java.util.AbstractList<T>> {\n        T m(V p);\n    }\n\n    void m(FI<? extends CharSequence, ? extends java.util.ArrayList<? extends CharSequence>> fip) { }\n\n    void test() {\n        m(p -> p.get(0));\n    }\n}\n");
        checkCompile(true, "TargetType52.out", "-XDrawDiagnostics", "TargetType52.java");
    }
}
