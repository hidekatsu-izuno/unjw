// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Ambig3.java
class Compilea6113a9664d8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("Ambig3.out",
                "Ambig3.java:14:14: compiler.err.name.clash.same.erasure: check(E), check(T)\nAmbig3.java:20:1: compiler.err.concrete.inheritance.conflict: check(E), Test<java.lang.String,java.lang.String>, check(T), Test<java.lang.String,java.lang.String>, Test<java.lang.String,java.lang.String>\n2 errors\n");
        fixture("Ambig3.java",
                "\n\n\n\n\n\n\n\n\nclass Test<T,E> {\n    public void check(T val){\n        System.out.println(\"Second check method being called\");\n    }\n    public E check(E val){\n        System.out.println(\"First check method being called\");\n        return null;\n    }\n }\n\nclass Test3 extends Test<String,String> { }\n\nclass ParametericMethodsTest3 {\n      public void assertion2() {\n            Test3 tRef = new Test3();\n            tRef.check(\"\");\n      }\n }\n");
        checkCompile(true, "Ambig3.out", "-XDrawDiagnostics", "Ambig3.java");
    }
}
