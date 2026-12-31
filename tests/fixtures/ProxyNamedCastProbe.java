public final class ProxyNamedCastProbe {
    public static void main(String[] args) {
        ProxyCastProbe.exercise(new ClassLoader("custom", ProxyCastProbe.class.getClassLoader()) {});
    }
}
