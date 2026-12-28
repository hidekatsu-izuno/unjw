// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8052070/DuplicateTypeParameter.java
class Compile43fbd4291525Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8052070");
        fixture("DuplicateTypeParameter.out",
                "DuplicateTypeParameter.java:8:40: compiler.err.already.defined: kindname.type.variable, T, kindname.class, DuplicateTypeParameter\nDuplicateTypeParameter.java:9:21: compiler.err.already.defined: kindname.type.variable, P, kindname.class, DuplicateTypeParameter.Inner\nDuplicateTypeParameter.java:15:20: compiler.err.already.defined: kindname.type.variable, D, kindname.class, Secondary\nDuplicateTypeParameter.java:11:25: compiler.err.already.defined: kindname.type.variable, M, kindname.class, Local\n4 errors\n");
        fixture("DuplicateTypeParameter.java",
                "\n\n\n\n\n\n\npublic class DuplicateTypeParameter<T, T, A> {\n    class Inner <P, P, Q> {}\n    public void foo() {\n        class Local <M, M, N> {};\n    }\n}\n\nclass Secondary<D, D, E> {}\n");
        checkCompile(true, "DuplicateTypeParameter.out", "-XDrawDiagnostics", "DuplicateTypeParameter.java");
    }
}
