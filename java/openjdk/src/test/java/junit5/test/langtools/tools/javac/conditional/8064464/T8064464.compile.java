// OpenJDK 25 compiler fixture: test/langtools/tools/javac/conditional/8064464/T8064464.java
class Compile4af92cf171d1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/conditional/8064464");
        fixture("T8064464.out",
                "T8064464.java:20:5: compiler.err.ref.ambiguous: f, kindname.method, f(java.lang.Object), T8064464, kindname.method, f(int), T8064464\nT8064464.java:21:5: compiler.err.ref.ambiguous: f, kindname.method, f(java.lang.Object), T8064464, kindname.method, f(int), T8064464\n2 errors\n");
        fixture("T8064464.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T8064464 {\n\n  String f(Object o) { return null; }\n  Integer f(int i) { return null; }\n\n  <X extends Integer> X id() { return null; }\n\n  void m(List<Integer> lx) {\n    Integer i1 = f(!lx.isEmpty() ? 0 : lx.get(0)); //ok --> f(int)\n    Integer i2 = f(!lx.isEmpty() ? lx.get(0) : 0); //ok --> f(int)\n    f(!lx.isEmpty() ? id() : 0); // ambiguous\n    f(!lx.isEmpty() ? 0 : id()); // ambiguous\n  }\n}\n");
        checkCompile(true, "T8064464.out", "-XDrawDiagnostics", "T8064464.java");
    }
}
