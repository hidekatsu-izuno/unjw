import java.beans.BeanProperty;
import java.beans.IntrospectionException;
import java.beans.Introspector;
import java.beans.JavaBean;
import java.beans.PropertyDescriptor;
import java.beans.SimpleBeanInfo;

public class BeanPropertyOverrideProbe {
    // JDK-8132669
    public static class Parent {
        public int getCount() { return 1; }
        public void setCount(int count) {}
    }

    public static class ParentBeanInfo extends SimpleBeanInfo {
        @Override public PropertyDescriptor[] getPropertyDescriptors() {
            try {
                PropertyDescriptor p = new PropertyDescriptor("count", Parent.class);
                p.setShortDescription("parent");
                p.setHidden(true);
                p.setExpert(true);
                p.setPreferred(true);
                return new PropertyDescriptor[]{p};
            } catch (IntrospectionException ex) {
                throw new AssertionError(ex);
            }
        }
    }

    @JavaBean
    public static class Child extends Parent {
        @Override @BeanProperty(description="child", hidden=false, expert=false, preferred=false)
        public int getCount() { return 2; }
        @Override public void setCount(int count) {}
    }

    public static void main(String[] args) throws Exception {
        check(Parent.class, "parent", true);
        check(Child.class, "child", false);
        check(Parent.class, "parent", true);
    }

    private static void check(Class<?> type, String description, boolean flag) throws Exception {
        for (PropertyDescriptor p : Introspector.getBeanInfo(type).getPropertyDescriptors()) {
            if (!"count".equals(p.getName())) continue;
            if (!description.equals(p.getShortDescription()) || p.isHidden() != flag
                    || p.isExpert() != flag || p.isPreferred() != flag)
                throw new AssertionError(type.getName() + " " + p);
            return;
        }
        throw new AssertionError("missing count");
    }
}
