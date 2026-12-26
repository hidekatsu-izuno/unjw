import java.beans.Expression;
import java.beans.Statement;

public class OpenJdkBeanOverloadProbe {
    private String selected;

    public void add(int value) { selected = "int"; }
    public void add(Integer value) { selected = "Integer"; }
    public String select(Integer value) { return "Integer"; }
    public String select(int value) { return "int"; }
    public int primitive(int value) { return value; }
    public void ambiguous(java.io.Serializable value) {}
    public void ambiguous(Comparable<?> value) {}

    public static void main(String[] args) throws Exception {
        OpenJdkBeanOverloadProbe bean = new OpenJdkBeanOverloadProbe();
        Object[] values = {1};
        new Statement(bean, "add", values).execute();
        if (!"Integer".equals(bean.selected)) throw new AssertionError(bean.selected);
        System.out.println("JDK-8077003 PASS");

        Object result = new Expression(bean, "select", values).getValue();
        if (!"Integer".equals(result)) throw new AssertionError(result);
        if (!values[0].equals(new Expression(bean, "primitive", values).getValue()))
            throw new AssertionError("primitive");
        try {
            new Statement(bean, "ambiguous", values).execute();
            throw new AssertionError("ambiguous");
        } catch (NoSuchMethodException expected) {}
        System.out.println("JDK-8189790 PASS");
    }
}
