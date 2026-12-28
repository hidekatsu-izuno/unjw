// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv09.java
class Compile8ea301de58b3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv09.out",
                "LambdaConv09.java:42:19: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf.1: LambdaConv09.Foo1, (compiler.misc.no.abstracts: kindname.interface, LambdaConv09.Foo1))\nLambdaConv09.java:43:19: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf.1: LambdaConv09.Foo2, (compiler.misc.no.abstracts: kindname.interface, LambdaConv09.Foo2))\nLambdaConv09.java:44:19: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf.1: LambdaConv09.Foo3, (compiler.misc.no.abstracts: kindname.interface, LambdaConv09.Foo3))\nLambdaConv09.java:46:19: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf.1: LambdaConv09.Foo5, (compiler.misc.no.abstracts: kindname.interface, LambdaConv09.Foo5))\n4 errors\n");
        fixture("LambdaConv09.java",
                "\n\n\n\n\n\n\n\n\n\nclass LambdaConv09 {\n\n    // Not a SAM type; not enough abstract methods\n    interface Foo1 {}\n\n    // SAM type; Foo has no abstract methods\n    interface Foo2 { boolean equals(Object object); }\n\n\n    // Not a SAM type; Foo still has no abstract methods\n    interface Foo3 extends Foo2 { public abstract String toString(); }\n\n    // SAM type; Bar has one abstract non-Object method\n    interface Foo4<T> extends Foo2 { int compare(T o1, T o2); }\n\n    // Not a SAM type; still no valid abstract methods\n    interface Foo5 {\n        boolean equals(Object object);\n        String toString();\n    }\n\n    // SAM type; Foo6 has one abstract non-Object method\n    interface Foo6<T> {\n        boolean equals(Object obj);\n        int compare(T o1, T o2);\n    }\n\n    // SAM type; Foo6 has one abstract non-Object method\n    interface Foo7<T> extends Foo2, Foo6<T> { }\n\n    void test() {\n        Foo1 f1 = ()-> { };\n        Foo2 f2 = ()-> { };\n        Foo3 f3 = x -> true;\n        Foo4 f4 = (x, y) -> 1;\n        Foo5 f5 = x -> true;\n        Foo6 f6 = (x, y) -> 1;\n        Foo7 f7 = (x, y) -> 1;\n    }\n}\n");
        checkCompile(true, "LambdaConv09.out", "-XDrawDiagnostics", "LambdaConv09.java");
    }
}
