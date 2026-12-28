// Compile the JDBC test doubles ahead of time. Keep unrelated interface
// methods unreachable, and fail on any unexpected driver call.
import java.lang.reflect.*;
import java.sql.*;
import java.util.*;

public class GenerateRowSetAdapters {
    static final Set<String> USED = new HashSet<>(Arrays.asList(
            "getMetaData", "getSQLKeywords", "getIdentifierQuoteString", "getCatalogSeparator",
            "isCatalogAtStart", "getAutoCommit", "setAutoCommit", "prepareStatement",
            "setObject", "setNull", "executeUpdate", "executeQuery", "commit", "setSavepoint", "releaseSavepoint", "rollback", "close"));

    public static void main(String[] args) {
        boolean jdbc = args.length > 0 && args[0].equals("--jdbc");
        boolean borrowed = args.length > 0 && args[0].equals("--borrowed");
        if (borrowed) USED.addAll(Arrays.asList("setTransactionIsolation", "setMaxRows",
                "setMaxFieldSize", "setEscapeProcessing", "setQueryTimeout", "locatorsUpdateCopy"));
        String probe = borrowed ? "CoreLibraryRowSetProbe" : jdbc ? "RowSetJdbcProbe" : "RowSetWriterProbe";
        System.out.println("import java.sql.*;");
        System.out.println("class Drivers { static Object create(Class<?> type, " + probe + " p) {");
        Class<?>[] interfaces = {Connection.class, DatabaseMetaData.class, PreparedStatement.class};
        if (!borrowed && !jdbc && args.length > 0) {
            String loader = "RowSetWriterProbe.class.getClassLoader()";
            // Keep the dynamic fallback in both variants. Only the literal
            // variant exposes the three exact interface arrays to the linker.
            if (args[0].equals("--literal-proxy")) {
                System.out.println("ClassLoader loader = " + loader + ";");
                loader = "loader";
                for (Class<?> type : interfaces) {
                    String literal = type.getSimpleName() + ".class";
                    System.out.println("if (type == " + literal + ") return "
                            + "java.lang.reflect.Proxy.newProxyInstance(loader,new Class<?>[]{"
                            + literal + "},p);");
                }
            }
            System.out.println("return java.lang.reflect.Proxy.newProxyInstance(" + loader + ",new Class<?>[]{type},p); }}");
            return;
        }
        for (Class<?> type : interfaces) {
            System.out.println("if (type == " + type.getSimpleName() + ".class) return new Test"
                    + type.getSimpleName() + "(p);");
        }
        System.out.println("throw new AssertionError(type); }}");
        for (Class<?> type : interfaces) {
            String name = "Test" + type.getSimpleName();
            System.out.println("@SuppressWarnings({\"unchecked\",\"deprecation\"})");
            System.out.println("class " + name + " implements " + type.getCanonicalName() + " {");
            System.out.println("final " + probe + " p; " + name + "(" + probe + " p){this.p=p;}");
            Method[] methods = type.getMethods();
            Arrays.sort(methods, Comparator.comparing(Method::toString));
            for (Method m : methods) {
                if (!Modifier.isAbstract(m.getModifiers())) continue;
                Class<?> result = m.getReturnType();
                StringJoiner params = new StringJoiner(", ");
                StringJoiner values = new StringJoiner(", ");
                int i = 0;
                for (Class<?> t : m.getParameterTypes()) {
                    params.add(t.getCanonicalName() + " a" + i);
                    values.add("a" + i++);
                }
                System.out.print("public " + result.getCanonicalName() + " " + m.getName() + "(" + params + ")");
                if (USED.contains(m.getName()) && Arrays.asList(m.getExceptionTypes()).contains(SQLException.class)) {
                    System.out.print(" throws SQLException {");
                    if (result != void.class) System.out.print("return (" + result.getCanonicalName() + ")");
                    System.out.println("p.dispatch(this, \"" + m.getName() + "\",new Object[]{" + values + "});}");
                } else {
                    System.out.println("{throw new AssertionError(\"" + m.getName() + "\");}");
                }
            }
            System.out.println("}");
        }
    }
}
