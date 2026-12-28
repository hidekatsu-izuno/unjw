// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6278587/T6278587Neg.java
class Compile4e30213d1be2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6278587");
        fixture("T6278587Neg.java",
                "\n\n\n\n\n\n\n\npublic abstract class T6278587Neg {\n    interface A<T extends A<T>> {}\n    interface B extends A<B> {}\n    interface C extends B {}\n    interface D<T> {}\n    abstract <T extends A<T>, S extends T> D<T> m(S s);\n    {\n        C c = null;\n        m(c);\n    }\n}\n");
        checkCompile(false, null, "T6278587Neg.java");
    }
}
