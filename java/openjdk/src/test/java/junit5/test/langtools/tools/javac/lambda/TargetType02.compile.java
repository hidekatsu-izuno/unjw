// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType02.java
class Compile2d8fee7feaf0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType02.out",
                "TargetType02.java:33:14: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: java.lang.String), (compiler.misc.lower.bounds: java.lang.Integer))\nTargetType02.java:34:9: compiler.err.ref.ambiguous: call3, kindname.method, <Z>call3(TargetType02.S1<Z>), TargetType02, kindname.method, <Z>call3(TargetType02.S2<Z>), TargetType02\nTargetType02.java:35:9: compiler.err.ref.ambiguous: call3, kindname.method, <Z>call3(TargetType02.S1<Z>), TargetType02, kindname.method, <Z>call3(TargetType02.S2<Z>), TargetType02\nTargetType02.java:37:20: compiler.err.ref.ambiguous: call4, kindname.method, <Z>call4(TargetType02.S1<Z>), TargetType02, kindname.method, <Z>call4(TargetType02.S2<Z>), TargetType02\n4 errors\n");
        fixture("TargetType02.java",
                "\n\n\n\n\n\n\n\n\n\npublic class TargetType02 {\n\n    interface S1<X extends Number> {\n        X m(Integer x);\n    }\n\n    interface S2<X extends String> {\n        abstract X m(Integer x);\n    }\n\n    static <Z extends Number> void call1(S1<Z> s) { }\n\n    static <Z extends String> void call2(S2<Z> s) { }\n\n    static <Z extends Number> void call3(S1<Z> s) { }\n    static <Z extends String> void call3(S2<Z> s) { }\n\n    static <Z extends Number> Z call4(S1<Z> s) { return null; }\n    static <Z extends String> Z call4(S2<Z> s) { return null; }\n\n    void test() {\n        call1(i -> { toString(); return i; });\n        call2(i -> { toString(); return i; });\n        call3(i -> { toString(); return i; });\n        call3(i -> {\n            toString();\n            return call4(j -> {\n                return j;\n            });\n        });\n    }\n}\n");
        checkCompile(true, "TargetType02.out", "-XDrawDiagnostics", "TargetType02.java");
    }
}
