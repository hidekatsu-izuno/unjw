// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference60.java
class Compilebfbf3888b420Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference60.out",
                "MethodReference60.java:26:44: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.array.ctor: int, compiler.misc.no.args, (compiler.misc.arg.length.mismatch)))\nMethodReference60.java:27:44: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.array.ctor: int, int,int, (compiler.misc.arg.length.mismatch)))\nMethodReference60.java:28:44: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.array.ctor: int, java.lang.String, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, int))))\nMethodReference60.java:29:42: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: int[], java.lang.Integer))\nMethodReference60.java:30:44: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: int[], java.lang.Integer[]))\n5 errors\n");
        fixture("MethodReference60.java",
                "\n\n\n\n\n\npublic class MethodReference60 {\n\n    interface ArrayFactory<X> {\n        X make(int size);\n    }\n\n    interface BadArrayFactory1<X> {\n        X make();\n    }\n\n    interface BadArrayFactory2<X> {\n        X make(int i1, int i2);\n    }\n\n    interface BadArrayFactory3<X> {\n        X make(String s);\n    }\n\n    public static void meth() {\n        BadArrayFactory1<int[]> factory1 = int[]::new; //param mismatch\n        BadArrayFactory2<int[]> factory2 = int[]::new; //param mismatch\n        BadArrayFactory3<int[]> factory3 = int[]::new; //param mismatch\n        ArrayFactory<Integer> factory4 = int[]::new; //return type mismatch\n        ArrayFactory<Integer[]> factory5 = int[]::new; //return type mismatch\n    }\n}\n");
        checkCompile(true, "MethodReference60.out", "-XDrawDiagnostics", "MethodReference60.java");
    }
}
