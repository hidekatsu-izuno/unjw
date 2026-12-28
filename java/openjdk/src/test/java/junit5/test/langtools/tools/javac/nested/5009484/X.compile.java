// OpenJDK 25 compiler fixture: test/langtools/tools/javac/nested/5009484/X.java
class Compileaaae808136e1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/nested/5009484");
        fixture("X.out",
                "X.java:22:30: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T, X)\n1 error\n");
        fixture("X.java",
                "\n\n\n\n\n\n\n\npublic class X<T> {\n   private T t;\n   X(T t) {\n       this.t = t;\n   }\n   public static void meth() {\n       new X<String>(\"OUTER\").bar();\n   }\n   void bar() {\n       new X<X>(this) {     // #1\n           void run() {\n               new Object() {  // #2\n                   void run() {\n                       X x = t;        // #3 <--- which t is bound ?\n                   System.out.println(x);\n                   }\n               }.run();\n           }\n       }.run();\n   }\n}\n");
        checkCompile(true, "X.out", "-XDrawDiagnostics", "X.java");
    }
}
