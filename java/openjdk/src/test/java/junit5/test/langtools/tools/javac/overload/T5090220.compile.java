// OpenJDK 25 compiler fixture: test/langtools/tools/javac/overload/T5090220.java
class Compile490f2e0b9161Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/overload");
        fixture("T5090220.out",
                "T5090220.java:16:9: compiler.err.ref.ambiguous: foo, kindname.method, foo(int,java.lang.Integer), T5090220, kindname.method, foo(java.lang.Integer,double), T5090220\n1 error\n");
        fixture("T5090220.java",
                "\n\n\n\n\n\n\nclass T5090220 {\n    static void foo(int i1, Integer i2) {\n        System.out.println(\"Integer\");\n    }\n    static void foo(Integer i1, double d) {\n        System.out.println(\"double\");\n    }\n    public static void meth() {\n        foo(5, 5);\n    }\n}\n");
        checkCompile(true, "T5090220.out", "-XDrawDiagnostics", "T5090220.java");
    }
}
