// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType01.java
class Compilecbe0c8ceda8bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType01.out",
                "TargetType01.java:22:9: compiler.err.ref.ambiguous: M, kindname.method, M(TargetType01.F_I_I), TargetType01, kindname.method, M(TargetType01.F_S_S), TargetType01\nTargetType01.java:23:20: compiler.err.ref.ambiguous: M, kindname.method, M(TargetType01.F_I_I), TargetType01, kindname.method, M(TargetType01.F_S_S), TargetType01\n2 errors\n");
        fixture("TargetType01.java",
                "\n\n\n\n\n\n\n\nclass TargetType01 {\n\n    interface Func<A,B> {\n        B call(A a);\n    }\n\n    interface F_I_I extends Func<Integer,Integer> {}\n    interface F_S_S extends Func<String,String> {}\n\n    static Integer M(F_I_I f){ return null; }\n    static String M(F_S_S f){ return null; }\n\n    static {\n        M(x1 -> {\n            return M( x2 -> {\n                return x1 + x2;\n            });\n        }); //ambiguous\n    }\n}\n");
        checkCompile(true, "TargetType01.out", "-XDrawDiagnostics", "TargetType01.java");
    }
}
