// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8169091/T8169091.java
class Compilef6dcf6f72760Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8169091");
        fixture("T8169091.java",
                "\n\n\n\n\n\n\nimport java.io.Serializable;\nimport java.util.Comparator;\n\ninterface T8169091 {\n    static <T extends Comparable<? super T>> Comparator<T> comparator() {\n        return (Comparator<T> & Serializable)T::compareTo;\n    }\n}\n");
        checkCompile(false, null, "T8169091.java");
    }
}
