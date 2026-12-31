// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.*;
import java.net.spi.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Stream;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

public class LocalResolverTest {
    public static class Provider extends InetAddressResolverProvider {
        public Provider() { super(); }
        public String name() { return "local-table"; }
        public InetAddressResolver get(Configuration config) {
            InvocationEvidence.callback();
            Objects.requireNonNull(config.builtinResolver());
            return new Table();
        }
    }

    static class Table implements InetAddressResolver {
        static final byte[] ADDRESS = {127, 0, 0, 17};
        public Stream<InetAddress> lookupByName(String host, LookupPolicy policy) throws UnknownHostException {
            if (!"unit.invalid".equals(host) || (policy.characteristics() & LookupPolicy.IPV4) == 0)
                throw new UnknownHostException(host);
            return Stream.of(InetAddress.getByAddress(host, ADDRESS));
        }
        public String lookupByAddress(byte[] address) throws UnknownHostException {
            if (!Arrays.equals(address, ADDRESS)) throw new UnknownHostException();
            return "unit.invalid";
        }
    }

    public static void main(String[] args) throws Exception {
        var provider = ServiceLoader.load(InetAddressResolverProvider.class).findFirst().orElseThrow();
        System.out.println(provider.name());
        var address = InetAddress.getByName("unit.invalid");
        System.out.println(address.getHostAddress());
        System.out.println(address.getCanonicalHostName());
    }

    @Test void providerRoundTripsPrivateMappingWithoutExternalResolution(@TempDir Path dir) throws Exception {
        var services = Files.createDirectories(dir.resolve("META-INF/services"));
        Files.writeString(services.resolve(InetAddressResolverProvider.class.getName()), Provider.class.getName());
        var output = IsolatedProvider.run(LocalResolverTest.class, dir);
        assertTrue(output.containsAll(List.of("local-table", "127.0.0.17", "unit.invalid")), output.toString());
        InetAddressResolver resolver = new Table();
        assertThrows(UnknownHostException.class, () -> resolver.lookupByAddress(new byte[]{127, 0, 0, 1}));
        assertEquals("unit.invalid", resolver.lookupByAddress(Table.ADDRESS));
    }
}
