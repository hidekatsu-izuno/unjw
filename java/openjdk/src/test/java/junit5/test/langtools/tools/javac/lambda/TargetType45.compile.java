// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType45.java
class Compilef4e99f93ed99Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType45.java",
                "\n\n\n\n\n\n\nclass TargetType45 {\n\n    interface Predicate<X> {\n        boolean apply(X x);\n    }\n\n    interface Mapper<X, Y> {\n        Y apply(X x);\n    }\n\n    class Foo<X> {\n        Foo<X> filter(Predicate<? super X> p) { return null; }\n    }\n\n    static <U, V> Predicate<U> compose(Predicate<? super V> pi, Mapper<? super U, ? extends V> m) { return null; }\n\n    static Predicate<Integer> isOdd = i -> i % 2 != 0;\n\n    void top10Counties(Foo<String> foos) {\n        foos.filter(compose(isOdd, (String e) -> e.length()));\n    }\n}\n");
        checkCompile(false, null, "TargetType45.java");
    }
}
