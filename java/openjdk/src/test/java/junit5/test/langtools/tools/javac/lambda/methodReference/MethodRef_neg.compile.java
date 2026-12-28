// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodRef_neg.java
class Compilebac7f812d082Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodRef_neg.out",
                "MethodRef_neg.java:30:15: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, bar, int, java.lang.String, kindname.class, MethodRef_neg, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, int))))\nMethodRef_neg.java:32:15: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: int, java.lang.String))\nMethodRef_neg.java:33:13: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, make, compiler.misc.no.args, java.lang.Integer, kindname.class, MethodRef_neg, (compiler.misc.arg.length.mismatch)))\nMethodRef_neg.java:34:13: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: void, java.lang.Integer))\n4 errors\n");
        fixture("MethodRef_neg.java",
                "\n\n\n\n\n\n\n\npublic class MethodRef_neg {\n\n    static interface A {void m(Integer i);}\n\n    static interface B {void m(String s);}\n\n    static interface C {Integer m();}\n\n    static interface D {String m();}\n\n\n    static void bar(int x) { }\n\n    int foo() {\n        return 5;\n    }\n\n    static void make() { }\n\n    void method() {\n        A a = MethodRef_neg::bar; //boxing on parameter type is ok\n        B b = MethodRef_neg::bar; //wrong parameter type, required: String, actual: int\n        C c = this::foo; //boxing on return type is ok\n        D d = this::foo; //wrong return type, required: String, actual: int\n        a = MethodRef_neg::make; //missing parameter\n        c = MethodRef_neg::make; //missing return type\n    }\n}\n");
        checkCompile(true, "MethodRef_neg.out", "-XDrawDiagnostics", "MethodRef_neg.java");
    }
}
