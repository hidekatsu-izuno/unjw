// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/5064736/T5064736.java
class Compile7de5a5697576Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/5064736");
        fixture("T5064736.out",
                "T5064736.java:14:34: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T5064736.Foo<compiler.misc.type.captureof: 1, ? super T5064736.A>, T5064736.Foo<U>)\n1 error\n");
        fixture("T5064736.java",
                "\n\n\n\n\n\n\npublic class T5064736 {\n    class A {}\n    class B extends A {}\n\n    public class Foo<T> {\n        public <U extends B> void foo(Foo<? super A> param) {\n            Foo<U> foo = (Foo<U>)param;\n        }\n    }\n}\n");
        checkCompile(true, "T5064736.out", "-XDrawDiagnostics", "T5064736.java");
    }
}
