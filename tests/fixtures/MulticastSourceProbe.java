import java.net.InetAddress;
import java.net.NetworkInterface;
import java.net.StandardProtocolFamily;
import java.nio.channels.DatagramChannel;
import java.nio.channels.MembershipKey;

// Exercise Linux source-specific membership on loopback without sending data.
public class MulticastSourceProbe {
    public static void main(String[] args) throws Exception {
        InetAddress source = InetAddress.getByName("::1");
        NetworkInterface network = NetworkInterface.getByInetAddress(source);
        InetAddress group = InetAddress.getByName("ff02::1234");
        try (DatagramChannel ch = DatagramChannel.open(StandardProtocolFamily.INET6)) {
            MembershipKey only = ch.join(group, network, source);
            System.out.println(only.isValid() + " " + source.equals(only.sourceAddress()));
            only.drop();
            System.out.println(only.isValid());
            MembershipKey all = ch.join(group, network);
            System.out.println(all == all.block(source));
            System.out.println(all == all.unblock(source));
            all.drop();
            System.out.println(all.isValid());
        }
    }
}
