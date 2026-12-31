// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class MemoryIOScenarioTest {

    @Test
    void caseByteArrayInputStreamMarkSupported62() throws Exception {
        java.io.ByteArrayInputStream value = new java.io.ByteArrayInputStream(new byte[]{1,2,3,4});
        assertEquals(true, value.markSupported());
    }

    @Test
    void caseCharArrayReaderRead92() throws Exception {
        java.io.CharArrayReader value = new java.io.CharArrayReader("hello".toCharArray());
        assertThrows(java.nio.ReadOnlyBufferException.class, () -> value.read(java.nio.CharBuffer.wrap("sample")));
    }

    @Test
    void caseCharArrayReaderMarkSupported95() throws Exception {
        java.io.CharArrayReader value = new java.io.CharArrayReader("hello".toCharArray());
        assertEquals(true, value.markSupported());
    }

    @Test
    void caseInputStreamReaderRead407() throws Exception {
        java.io.InputStreamReader value = new java.io.InputStreamReader(new java.io.ByteArrayInputStream(new byte[]{65,66,67}),java.nio.charset.StandardCharsets.UTF_8);
        assertThrows(java.nio.ReadOnlyBufferException.class, () -> value.read(java.nio.CharBuffer.wrap("sample")));
    }

    @Test
    void caseObjectStreamClassToString598() throws Exception {
        java.io.ObjectStreamClass value = java.io.ObjectStreamClass.lookup(String.class);
        assertEquals("java.lang.String: static final long serialVersionUID = -6849794470754667710L;", value.toString());
    }

    @Test
    void caseObjectStreamFieldToString647() throws Exception {
        java.io.ObjectStreamField value = new java.io.ObjectStreamField("abc",String.class);
        assertEquals("Ljava/lang/String; abc", value.toString());
    }

    @Test
    void caseReaderRead891() throws Exception {
        java.io.Reader value = new java.io.StringReader("alpha");
        assertEquals(1, value.read(new char[]{'A', 'A', 'A'}, 1, 1));
    }

    @Test
    void caseReaderReadAllLines892() throws Exception {
        java.io.Reader value = new java.io.StringReader("alpha");
        assertEquals(1, value.readAllLines().size());
    }

    @Test
    void caseReaderReadAllAsString893() throws Exception {
        java.io.Reader value = new java.io.StringReader("alpha");
        assertEquals("alpha", value.readAllAsString());
    }

    @Test
    void caseReaderReady895() throws Exception {
        java.io.Reader value = new java.io.StringReader("alpha");
        assertEquals(true, value.ready());
    }

    @Test
    void caseReaderMarkSupported896() throws Exception {
        java.io.Reader value = new java.io.StringReader("alpha");
        assertEquals(true, value.markSupported());
    }

    @Test
    void caseStringReaderSkip957() throws Exception {
        java.io.StringReader value = new java.io.StringReader("alpha");
        assertEquals(1L, value.skip(1L));
    }

    @Test
    void caseStringReaderMarkSupported959() throws Exception {
        java.io.StringReader value = new java.io.StringReader("alpha");
        assertEquals(true, value.markSupported());
    }

    @Test
    void caseInet4AddressIsMulticastAddress7125() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isMulticastAddress());
    }

    @Test
    void caseInet4AddressIsAnyLocalAddress7126() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isAnyLocalAddress());
    }

    @Test
    void caseInet4AddressIsLoopbackAddress7127() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(true, value.isLoopbackAddress());
    }

    @Test
    void caseInet4AddressIsLinkLocalAddress7128() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isLinkLocalAddress());
    }

    @Test
    void caseInet4AddressIsSiteLocalAddress7129() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isSiteLocalAddress());
    }

    @Test
    void caseInet4AddressIsMCGlobal7130() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isMCGlobal());
    }

    @Test
    void caseInet4AddressIsMCNodeLocal7131() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isMCNodeLocal());
    }

    @Test
    void caseInet4AddressIsMCLinkLocal7132() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isMCLinkLocal());
    }

    @Test
    void caseInet4AddressIsMCSiteLocal7133() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isMCSiteLocal());
    }

    @Test
    void caseInet4AddressIsMCOrgLocal7134() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.isMCOrgLocal());
    }

    @Test
    void caseInet4AddressGetAddress7135() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals("[[127, 0, 0, 1]]", java.util.Arrays.deepToString(new Object[]{value.getAddress()}));
    }

    @Test
    void caseInet4AddressGetHostAddress7136() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals("127.0.0.1", value.getHostAddress());
    }

    @Test
    void caseInet4AddressEquals7138() throws Exception {
        java.net.Inet4Address value = (java.net.Inet4Address) java.net.InetAddress.getByAddress(new byte[]{127,0,0,1});
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseInet6AddressIsMulticastAddress7143() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isMulticastAddress());
    }

    @Test
    void caseInet6AddressIsAnyLocalAddress7144() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(true, value.isAnyLocalAddress());
    }

    @Test
    void caseInet6AddressIsLoopbackAddress7145() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isLoopbackAddress());
    }

    @Test
    void caseInet6AddressIsLinkLocalAddress7146() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isLinkLocalAddress());
    }

    @Test
    void caseInet6AddressIsSiteLocalAddress7147() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isSiteLocalAddress());
    }

    @Test
    void caseInet6AddressIsMCGlobal7148() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isMCGlobal());
    }

    @Test
    void caseInet6AddressIsMCNodeLocal7149() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isMCNodeLocal());
    }

    @Test
    void caseInet6AddressIsMCLinkLocal7150() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isMCLinkLocal());
    }

    @Test
    void caseInet6AddressIsMCSiteLocal7151() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isMCSiteLocal());
    }

    @Test
    void caseInet6AddressIsMCOrgLocal7152() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals(false, value.isMCOrgLocal());
    }

    @Test
    void caseInet6AddressGetAddress7153() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals("[[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{value.getAddress()}));
    }

    @Test
    void caseInet6AddressGetHostAddress7156() throws Exception {
        java.net.Inet6Address value = (java.net.Inet6Address) java.net.InetAddress.getByAddress(new byte[16]);
        assertEquals("0:0:0:0:0:0:0:0", value.getHostAddress());
    }

    @Test
    void caseCharsetDisplayName8479() throws Exception {
        java.nio.charset.Charset value = java.nio.charset.StandardCharsets.UTF_8;
        assertEquals("UTF-8", value.displayName());
    }

    @Test
    void caseCharsetCompareTo8489() throws Exception {
        java.nio.charset.Charset value = java.nio.charset.StandardCharsets.UTF_8;
        assertEquals(0, value.compareTo(java.nio.charset.StandardCharsets.UTF_8));
    }

    @Test
    void caseCharsetToString8492() throws Exception {
        java.nio.charset.Charset value = java.nio.charset.StandardCharsets.UTF_8;
        assertEquals("UTF-8", value.toString());
    }

    @Test
    void caseFileTimeCompareTo8991() throws Exception {
        java.nio.file.attribute.FileTime value = java.nio.file.attribute.FileTime.fromMillis(1000);
        assertEquals(0, value.compareTo(java.nio.file.attribute.FileTime.fromMillis(1000)));
    }
}
