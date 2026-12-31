// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.FileDescriptor;
import java.net.InetAddress;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

// JDK 25 rejects legacy checks even on a standalone, uninstalled manager.
// None of these calls executes a command, opens a file or sends network traffic.
@SuppressWarnings({"removal", "deprecation"})
class LegacyPermissionTest {
    private final SecurityManager manager = new SecurityManager();

    @Test void processAndFileChecksDenyBothNamesAndDescriptors() {
        assertThrows(SecurityException.class, () -> manager.checkExec("example"));
        assertThrows(SecurityException.class, () -> manager.checkLink("example"));
        assertThrows(SecurityException.class, () -> manager.checkRead(FileDescriptor.in));
        assertThrows(SecurityException.class, () -> manager.checkRead("input"));
        assertThrows(SecurityException.class, () -> manager.checkRead("input", new Object()));
        assertThrows(SecurityException.class, () -> manager.checkWrite(FileDescriptor.out));
        assertThrows(SecurityException.class, () -> manager.checkWrite("output"));
        assertThrows(SecurityException.class, () -> manager.checkDelete("output"));
        assertThrows(SecurityException.class, manager::checkPrintJobAccess);
    }

    @Test void networkChecksDenyLocalAndMulticastDestinations() throws Exception {
        String loopback = InetAddress.getLoopbackAddress().getHostAddress();
        var group = InetAddress.getByAddress(new byte[]{(byte) 239, 1, 2, 3});
        assertTrue(group.isMulticastAddress());
        assertThrows(SecurityException.class, () -> manager.checkConnect(loopback, 8080));
        assertThrows(SecurityException.class, () -> manager.checkConnect(loopback, 8080, new Object()));
        assertThrows(SecurityException.class, () -> manager.checkListen(0));
        assertThrows(SecurityException.class, () -> manager.checkAccept(loopback, 8080));
        assertThrows(SecurityException.class, () -> manager.checkMulticast(group));
        assertThrows(SecurityException.class, () -> manager.checkMulticast(group, (byte) 1));
    }

    @Test void propertyAndPackageChecksDenyEvenPublicNames() {
        assertThrows(SecurityException.class, () -> manager.checkPermission(new RuntimePermission("getClassLoader")));
        assertThrows(SecurityException.class, manager::checkPropertiesAccess);
        assertThrows(SecurityException.class, () -> manager.checkPropertyAccess("java.version"));
        assertThrows(SecurityException.class, () -> manager.checkPackageAccess("java.lang"));
        assertThrows(SecurityException.class, () -> manager.checkPackageDefinition("example"));
        assertThrows(SecurityException.class, () -> manager.checkSecurityAccess("getPolicy"));
    }
}
