// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8024207/FlowCrashTest.java
class Compile7292de853dd6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8024207");
        fixture("FlowCrashTest.out",
                "FlowCrashTest.java:18:42: compiler.err.cant.apply.symbols: kindname.method, toMap, @49,@19:49,@20:49,{(compiler.misc.inapplicable.method: kindname.method, java.util.stream.Collectors, <T,K,U>toMap(java.util.function.Function<? super T,? extends K>,java.util.function.Function<? super T,? extends U>), (compiler.misc.infer.arg.length.mismatch: T,K,U)),(compiler.misc.inapplicable.method: kindname.method, java.util.stream.Collectors, <T,K,U>toMap(java.util.function.Function<? super T,? extends K>,java.util.function.Function<? super T,? extends U>,java.util.function.BinaryOperator<U>), (compiler.misc.infer.no.conforming.assignment.exists: T,K,U, (compiler.misc.incompatible.arg.types.in.lambda))),(compiler.misc.inapplicable.method: kindname.method, java.util.stream.Collectors, <T,K,U,M>toMap(java.util.function.Function<? super T,? extends K>,java.util.function.Function<? super T,? extends U>,java.util.function.BinaryOperator<U>,java.util.function.Supplier<M>), (compiler.misc.infer.arg.length.mismatch: T,K,U,M))}\n1 error\n");
        fixture("FlowCrashTest.java",
                "\n\n\n\n\n\n\nimport java.util.*;\nimport java.util.stream.*;\n\npublic class FlowCrashTest {\n    static class ViewId { }\n\n    public void crash() {\n\n        Map<ViewId,String> viewToProfile = null;\n        new TreeMap<>(viewToProfile.entrySet().stream()\n                      .collect(Collectors.toMap((vid, prn) -> prn,\n                                                (vid, prn) -> Arrays.asList(vid),\n                                                (a, b) -> { a.addAll(b); return a; })));\n\n    }\n}\n");
        checkCompile(true, "FlowCrashTest.out", "-XDrawDiagnostics", "FlowCrashTest.java");
    }
}
