//! Public signatures shared by javac and the guest linker.
pub const SERVER: &str = "unjw/management/RemoteJmxServer";
pub const TLS_INIT: &str = "(Ljava/net/InetAddress;ILjavax/management/MBeanServerConnection;Ljavax/management/remote/JMXAuthenticator;Ljavax/net/ssl/SSLContext;)V";
pub const METHODS: &[(&str, &str)] = &[
    (
        "<init>",
        "(Ljava/net/InetAddress;ILjavax/management/MBeanServerConnection;Ljavax/management/remote/JMXAuthenticator;)V",
    ),
    ("<init>", TLS_INIT),
    ("getPort", "()I"),
    ("serve", "()V"),
    ("serveOnce", "()V"),
    ("close", "()V"),
];
