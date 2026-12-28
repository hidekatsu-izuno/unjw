// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg16.java
class Compile22c03d8b12a4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg16.out",
                "Neg16.java:29:33: compiler.warn.diamond.redundant.args\n1 warning\n");
        fixture("Neg16.java",
                "\n\n\n\n\n\n\nclass Neg16 {\n\n   interface Predicate<T> {\n        default boolean test(T t) {\n            System.out.println(\"Default method\");\n            return false;\n        }\n    }\n\n    static void someMethod(Predicate<? extends Number> p) {\n        if (!p.test(null))\n            throw new Error(\"Blew it\");\n    }\n\n    public static void main(String[] args) {\n        someMethod(new Predicate<Integer>() { // cannot convert to diamond\n            public boolean test(Integer n) {\n                System.out.println(\"Override\");\n                return true;\n            }\n        });\n        someMethod(new Predicate<Number>() { // can convert to diamond.\n            public boolean test(Number n) {\n                System.out.println(\"Override\");\n                return true;\n            }\n        });\n    }\n}\n");
        checkCompile(false, "Neg16.out", "-Xlint:-options", "Neg16.java", "-XDrawDiagnostics", "-XDfind=diamond");
    }
}
