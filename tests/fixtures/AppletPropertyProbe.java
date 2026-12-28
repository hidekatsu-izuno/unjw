import java.applet.Applet;
import java.beans.Introspector;
import java.beans.PropertyDescriptor;

// JDK-4164323. No Applet instance or display is required.
public class AppletPropertyProbe {
    public static class Example extends Applet {
        public String getStatusText() { return ""; }
        public void setStatusText(String value) { firePropertyChange("statusText", "", value); }
    }

    public static void main(String[] args) throws Exception {
        for (Class<?> bean : new Class<?>[]{Applet.class, Example.class}) {
            boolean active = false, custom = false;
            for (PropertyDescriptor p : Introspector.getBeanInfo(bean).getPropertyDescriptors()) {
                if ("active".equals(p.getName())) active = true;
                if ("statusText".equals(p.getName())) custom = p.isBound();
                if (p.getReadMethod() != null && p.getReadMethod().getDeclaringClass() == Applet.class
                        && p.getWriteMethod() == null && p.isBound())
                    throw new AssertionError(p.getName());
            }
            if (!active || (bean == Example.class && !custom)) throw new AssertionError(bean);
        }
    }
}
