// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/EffectivelyFinal01.java
class Compile5e3ceda3c749Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("EffectivelyFinal01.out",
                "EffectivelyFinal01.java:15:65: compiler.err.cant.ref.non.effectively.final.var: nefPar, (compiler.misc.lambda)\n1 error\n");
        fixture("EffectivelyFinal01.java",
                "\n\n\n\n\n\n\nclass EffectivelyFinal01 {\n\n    interface SAM {\n        Integer m(Integer i);\n    }\n\n    void test(Integer nefPar) {\n        SAM s = (Integer h) ->  { Integer k = 0; return k + h + nefPar; };\n        nefPar++;  //non-effectively final\n    }\n}\n");
        checkCompile(true, "EffectivelyFinal01.out", "-XDrawDiagnostics", "EffectivelyFinal01.java");
    }
}
