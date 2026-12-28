// OpenJDK 25 compiler fixture: test/langtools/tools/javac/CaptureInSubtype.java
class Compilefd0ae26143b6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("CaptureInSubtype.out",
                "CaptureInSubtype.java:38:17: compiler.err.override.incompatible.ret: (compiler.misc.cant.override: m(), CaptureInSubtype.ShowFlaw, m(), CaptureInSubtype.SuperOfShowFlaw), CaptureInSubtype.Flaw<?>, CaptureInSubtype.SuperOfFlaw<java.util.List<?>>\n1 error\n");
        fixture("CaptureInSubtype.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.List;\nimport java.util.ArrayList;\n\npublic class CaptureInSubtype {\n\n    static class SuperOfFlaw<S>{\n        S s;\n        S get() { return s;}\n        void put(S a) { s = a;}\n\n        SuperOfFlaw(S a) { s = a;}\n    }\n\n    static class Flaw<T> extends SuperOfFlaw<List<T>> {\n        List<T> fetch(){return s;}\n\n        Flaw(T t){super(new ArrayList<T>()); s.add(t);}\n    }\n\n    static class SuperOfShowFlaw {\n\n        SuperOfFlaw<List<?>> m(){return null;}\n    }\n\n\n    public static class ShowFlaw extends SuperOfShowFlaw {\n        static Flaw<Number> fn =  new Flaw<Number>(Integer.valueOf(3));\n\n        Flaw<?> m(){return fn;}\n    }\n}\n");
        checkCompile(true, "CaptureInSubtype.out", "-XDrawDiagnostics", "CaptureInSubtype.java");
    }
}
