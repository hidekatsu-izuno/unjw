import java.beans.beancontext.*;
import java.util.Iterator;

@SuppressWarnings({"removal", "unchecked"})
public class BeanContextParentProbe implements BeanContextServiceProvider, BeanContextServiceRevokedListener {
    private final BeanContextServicesSupport group = new BeanContextServicesSupport();
    private final BeanContextChildSupport member = new BeanContextChildSupport();
    private int notifications;

    public Object getService(BeanContextServices context, Object client, Class type, Object selector) {
        return this;
    }

    public void releaseService(BeanContextServices context, Object client, Object service) {}
    public Iterator<?> getCurrentServiceSelectors(BeanContextServices context, Class type) { return null; }
    public void serviceRevoked(BeanContextServiceRevokedEvent event) {}

    private void check(boolean attached) {
        if (group.hasService(String.class) != attached) throw new AssertionError("hasService");
        try {
            Object result = group.getService(member, this, String.class, null, this);
            if (result != (attached ? this : null)) throw new AssertionError("service");
            if (result != null) group.releaseService(member, this, result);
        } catch (java.util.TooManyListenersException e) {
            throw new AssertionError(e);
        }
    }

    public static void main(String[] args) {
        BeanContextParentProbe probe = new BeanContextParentProbe();
        BeanContextServicesSupport parent = new BeanContextServicesSupport();
        parent.addService(String.class, probe);
        probe.group.add(probe.member);
        probe.group.addPropertyChangeListener("beanContext", event -> {
            probe.check(event.getNewValue() != null);
            probe.notifications++;
        });
        parent.add(probe.group);
        probe.check(true);
        parent.remove(probe.group);
        probe.check(false);
        if (probe.notifications != 2) throw new AssertionError("notification count");

        BeanContextChildSupport child = new BeanContextChildSupport();
        BeanContextProxy proxy = () -> child;
        child.addVetoableChangeListener("beanContext", event -> {
            throw new java.beans.PropertyVetoException("refused", event);
        });
        try {
            parent.add(proxy);
            throw new AssertionError("veto ignored");
        } catch (IllegalStateException expected) {
            if (parent.contains(proxy) || parent.contains(child))
                throw new AssertionError("vetoed proxy still registered");
        }
    }
}
