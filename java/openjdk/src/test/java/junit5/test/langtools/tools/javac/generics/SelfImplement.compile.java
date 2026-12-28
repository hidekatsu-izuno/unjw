// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/SelfImplement.java
class Compile5554eeb6f585Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("SelfImplement.out",
                "SelfImplement.java:15:21: compiler.err.concrete.inheritance.conflict: f(T), SelfImplement.A<java.lang.Integer>, f(java.lang.Integer), SelfImplement.A<java.lang.Integer>, SelfImplement.A<java.lang.Integer>\n1 error\n");
        fixture("SelfImplement.java",
                "\n\n\n\n\n\n\n\n\nclass SelfImplement {\n    static abstract class A<T> {\n        abstract void f(T t);\n        public int f(Integer t) { return 3; }\n    }\n    static abstract class B extends A<Integer> {\n        // error: A<Integer>.f(Integer) returning int can't implement\n        //        A<Integer>.f(Integer) returning void.\n    }\n}\n");
        checkCompile(true, "SelfImplement.out", "-XDrawDiagnostics", "SelfImplement.java");
    }
}
