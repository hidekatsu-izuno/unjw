import java.beans.BeanInfo;
import java.beans.Introspector;

public class BeanInfoVariantProbe {
    public static class Parent {
        public int getParentValue() { return 1; }
    }

    public static class Child extends Parent {
        public int getValue() { return 2; }
    }

    public static void main(String[] args) throws Exception {
        Class<?> bean = Child.class;
        Class<?>[] stops = {null, Object.class, Parent.class};
        int[] flags = {Introspector.USE_ALL_BEANINFO,
                Introspector.IGNORE_IMMEDIATE_BEANINFO, Introspector.IGNORE_ALL_BEANINFO};
        BeanInfo[][] variants = new BeanInfo[3][3];
        for (int i = 0; i < stops.length; i++) {
            for (int j = 0; j < flags.length; j++) {
                BeanInfo info = Introspector.getBeanInfo(bean, stops[i], flags[j]);
                variants[i][j] = info;
                if (info.getPropertyDescriptors().length != 3 - i)
                    throw new AssertionError("stop " + i);
                if (j > 0 && info == variants[i][j - 1])
                    throw new AssertionError("flags");
            }
        }
        for (int i = 0; i < stops.length; i++) {
            for (int j = 0; j < flags.length; j++) {
                if (Introspector.getBeanInfo(bean, stops[i], flags[j]) != variants[i][j])
                    throw new AssertionError("cache " + i + " " + j);
            }
        }
        BeanInfo parent = Introspector.getBeanInfo(Parent.class);
        Introspector.flushFromCaches(bean);
        if (parent != Introspector.getBeanInfo(Parent.class)) throw new AssertionError("parent");
        for (int i = 0; i < stops.length; i++) {
            for (int j = 0; j < flags.length; j++) {
                if (Introspector.getBeanInfo(bean, stops[i], flags[j]) == variants[i][j])
                    throw new AssertionError("flush " + i + " " + j);
            }
        }
        BeanInfo before = Introspector.getBeanInfo(bean, Parent.class);
        Introspector.flushCaches();
        if (before == Introspector.getBeanInfo(bean, Parent.class)) throw new AssertionError("flush all");
    }
}
