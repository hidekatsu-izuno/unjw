// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T7126754.java
class Compile12f50559c160Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T7126754.java",
                "\n\n\n\n\n\n\nimport java.util.List;\nimport java.util.Set;\n\npublic class T7126754 {\n  public static void main(String[] args) {\n    List<Set<? extends String>> a = null;\n    List<? extends Set<? extends String>> b = a;\n\n    List<? extends Set<? extends String>> c = null;\n    List<Set<? extends String>> d = (List<Set<? extends String>>)c;\n  }\n}\n");
        checkCompile(false, null, "T7126754.java");
    }
}
