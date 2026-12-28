// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/EnumMembersOrder.java
class Compile59320180dc6eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("EnumMembersOrder.out",
                "EnumMembersOrder.java:11:16: compiler.err.expected2: ')', ','\nEnumMembersOrder.java:11:18: compiler.err.expected3: ',', '}', ';'\nEnumMembersOrder.java:11:20: compiler.err.enum.constant.expected\n3 errors\n");
        fixture("EnumMembersOrder.java",
                "\n\n\n\n\n\n\n\nenum Days {\n\n    Days(String d) { day = d; } // constructor\n\n    // enum constants\n    WEEKEND(\"SAT\"),\n    WEEKDAY(\"MON\");\n\n    private String day;\n\n}\n\n");
        checkCompile(true, "EnumMembersOrder.out", "-XDrawDiagnostics", "EnumMembersOrder.java");
    }
}
