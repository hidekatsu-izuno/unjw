public final class ProxyOverrideCastProbe extends ClassLoader {
    private int calls;
    private boolean ready;

    private ProxyOverrideCastProbe() {
        super("declared", ProxyCastProbe.class.getClassLoader());
        ready = true;
    }

    @Override
    public String getName() {
        calls++;
        return ready ? "late" : "initial";
    }

    public static void main(String[] args) {
        ProxyOverrideCastProbe loader = new ProxyOverrideCastProbe();
        ProxyCastProbe.exercise(loader);
        System.out.println("calls=" + loader.calls + " declared=" + loader.originalName());
    }

    private String originalName() {
        return super.getName();
    }
}
