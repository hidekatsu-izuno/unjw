// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/T6450290.java
class Compileaa3d296780a7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards");
        fixture("T6450290.out",
                "T6450290.java:19:24: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T6450290.Box<T6450290.B,T6450290.B>, T6450290.Box<compiler.misc.type.captureof: 1, ?,compiler.misc.type.captureof: 2, ?>)\n1 error\n");
        fixture("T6450290.java",
                "\n\n\n\n\n\n\n\npublic class T6450290 {\n    static class Box<X extends Box<?,?>, T extends X> {\n        T value;\n        Box<X, T> same;\n    }\n\n    static class A extends Box<A,A> {}\n    static class B extends Box<B,B> {}\n    public static void meth() {\n        Box<?,?> b = new Box<Box<A,A>,Box<A,A>>();\n        b.value.same = new Box<B,B>(); //javac misses this bad assignment\n    }\n}\n");
        checkCompile(true, "T6450290.out", "-XDrawDiagnostics", "T6450290.java");
    }
}
