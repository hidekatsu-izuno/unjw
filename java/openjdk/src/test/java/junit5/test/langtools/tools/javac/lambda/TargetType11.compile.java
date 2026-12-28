// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType11.java
class Compile8ecd1a0c85adTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType11.java",
                "\n\n\n\n\n\n\n\n\nclass TargetType11 {\n    interface Predicate<X> {\n        boolean apply(X c);\n    }\n\n    static class Test {\n        public <T> Predicate<T> and(Predicate<? super T>... first) { return null; }\n        public Predicate<Character> forPredicate(Predicate<? super Character> predicate) { return null; }\n\n        Predicate<Character> c2 = forPredicate(c -> c.compareTo('e') < 0);\n        Predicate<Integer> k = and(i -> i > 0, i -> i % 2 == 0);\n    }\n}\n");
        checkCompile(false, null, "TargetType11.java");
    }
}
