import jakarta.el.*;

public class ElRecordProbe {
    public interface Labelled {
        default String inherited() { return "default"; }
    }
    public interface MoreLabels extends Labelled {
        default String second() { return "second"; }
    }
    public record Item(String title, int count) implements MoreLabels {
        public static String category() { return "item"; }
        public String label(int n) { return "wrong overload"; }
        public int count() { return count + 1; }
        public String label() { return title + ":" + count; }
        public String failure() { throw new IllegalStateException("fail"); }
    }
    static class Context extends ELContext {
        public ELResolver getELResolver() { return null; }
        public FunctionMapper getFunctionMapper() { return null; }
        public VariableMapper getVariableMapper() { return null; }
    }

    public static void main(String[] args) {
        Context c = new Context();
        ELResolver r = new RecordELResolver();
        Item bean = new Item("test", 4);
        System.out.println(r.getCommonPropertyType(c, bean) + ":" + r.getCommonPropertyType(c, "other"));
        for (String name : new String[]{"title", "count", "label", "inherited", "second", "category", "getClass"}) {
            c.setPropertyResolved(false);
            System.out.println(r.getValue(c, bean, name) + ":" + c.isPropertyResolved());
            System.out.println(r.getType(c, bean, name) + ":" + r.isReadOnly(c, bean, name));
        }
        try { r.setValue(c, bean, "title", "changed"); }
        catch (PropertyNotWritableException expected) { System.out.println("read-only:" + c.isPropertyResolved()); }
        try { r.getValue(c, bean, "unknown"); }
        catch (PropertyNotFoundException expected) { System.out.println("unknown:" + c.isPropertyResolved()); }
        try { r.getValue(c, bean, "failure"); }
        catch (ELException e) {
            Throwable cause = e.getCause();
            System.out.println(cause.getClass().getName() + ":" + cause.getMessage());
        }
        c.setPropertyResolved(false);
        System.out.println(r.getValue(c, bean, null) + ":" + r.getValue(c, "other", "length")
                + ":" + c.isPropertyResolved());
    }
}
