package proxy.peer.closed;

public interface HiddenDefault {
    default int value() { return 42; }
}

interface PrivateDefault {
    default int value() { return 73; }
}
