// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/7177306/T7177306b.java
class Compile7a41a5a2f68aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/7177306");
        fixture("T7177306b.out",
                "T7177306b.java:15:9: compiler.err.cant.apply.symbol: kindname.method, m, java.util.List<? super T>,S,java.lang.Class<java.lang.Object>, java.util.List<java.lang.Integer>,java.util.List<java.lang.String>,java.lang.Class, kindname.class, T7177306b, (compiler.misc.incompatible.bounds: T, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.upper.bounds: java.lang.Integer,java.lang.Object))\n1 error\n");
        fixture("T7177306b.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T7177306b {\n\n    <T, S extends List<T>> List<T> m(List<? super T> arg1, S arg2, Class<Object> arg3) { return arg2; }\n\n    void test(List<Integer> li, List<String> ls, Class c) {\n        m(li, ls, c);\n        // should fail, because of bounds T <: Integer, S :> List<String>\n    }\n}\n");
        checkCompile(true, "T7177306b.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T7177306b.java");
    }
}
