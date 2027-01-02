import java.awt.color.ColorSpace;
import java.awt.color.ICC_Profile;
import java.io.ByteArrayInputStream;
import java.util.Base64;
import javax.sound.midi.MidiSystem;
import javax.sound.sampled.AudioSystem;

// Each entry point is packaged alone so unrelated imports cannot reach the launcher.
class NativeAwt {
    public static void main(String[] args) {
        System.out.println(java.awt.Color.HSBtoRGB(0.5f, 0.75f, 1f));
    }
}

class NativeFile {
    public static void main(String[] args) {
        java.io.File file = new java.io.File("missing.txt");
        System.out.println(file.getName());
        System.out.println(file.exists());
    }
}

class NativeZip {
    public static void main(String[] args) throws Exception {
        java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
        try (java.util.zip.ZipOutputStream zip = new java.util.zip.ZipOutputStream(bytes)) {
            zip.putNextEntry(new java.util.zip.ZipEntry("sample"));
            zip.write(42);
        }
        try (java.util.zip.ZipInputStream zip = new java.util.zip.ZipInputStream(
                new ByteArrayInputStream(bytes.toByteArray()))) {
            System.out.println(zip.getNextEntry().getName());
            System.out.println(zip.read());
        }
    }
}

class NativeJdbc {
    public static void main(String[] args) {
        System.out.println(java.sql.Date.valueOf("2024-02-29"));
    }
}

class NativeIcc {
    public static void main(String[] args) {
        byte[] header = ICC_Profile.getInstance(ColorSpace.CS_sRGB).getData(ICC_Profile.icSigHead);
        System.out.println(header.length);
        System.out.println(header[36]);
    }
}

class NativeBase64 {
    public static void main(String[] args) {
        System.out.println(Base64.getEncoder().encodeToString(new byte[]{0, 1, 2, -1}));
    }
}

class NativeMidi {
    public static void main(String[] args) throws Exception {
        byte[] header = {'M','T','h','d', 0,0,0,6, 0,1, 0,1, 1, (byte)224};
        System.out.println(MidiSystem.getMidiFileFormat(new ByteArrayInputStream(header)).getResolution());
    }
}

class NativeSampled {
    public static void main(String[] args) throws Exception {
        byte[] wave = {
            'R','I','F','F', 38,0,0,0, 'W','A','V','E', 'f','m','t',' ',
            16,0,0,0, 1,0, 1,0, 64,31,0,0, 64,31,0,0, 1,0, 8,0,
            'd','a','t','a', 2,0,0,0, 0,0
        };
        System.out.println(AudioSystem.getAudioFileFormat(new ByteArrayInputStream(wave)).getFrameLength());
    }
}

class NativeTcp {
    public static void main(String[] args) throws Exception {
        java.net.InetAddress local = java.net.InetAddress.getByName("127.0.0.1");
        try (java.net.ServerSocket listener = new java.net.ServerSocket(0, 1, local);
             java.net.Socket client = new java.net.Socket(local, listener.getLocalPort());
             java.net.Socket server = listener.accept()) {
            client.getOutputStream().write(42);
            System.out.println(server.getInputStream().read());
        }
    }
}

class NativeListener {
    public static void main(String[] args) throws Exception {
        java.net.InetAddress local = java.net.InetAddress.getByName("127.0.0.1");
        try (java.net.ServerSocket listener = new java.net.ServerSocket(0, 1, local)) {
            System.out.println(listener.isBound());
        }
    }
}

class NativeXml {
    public static void main(String[] args) throws Exception {
        var builder = javax.xml.parsers.DocumentBuilderFactory.newInstance().newDocumentBuilder();
        var doc = builder.newDocument();
        var root = doc.createElement("order");
        doc.appendChild(root);
        root.setAttribute("id", "42");
        System.out.println(doc.getDocumentElement().getAttribute("id"));
    }
}

class NativeDigest {
    public static void main(String[] args) throws Exception {
        java.security.MessageDigest hash = java.security.MessageDigest.getInstance("SHA-256");
        System.out.println(java.util.Arrays.toString(hash.digest(new byte[]{97, 98, 99})));
    }
}

class NativeTime {
    public static void main(String[] args) {
        System.out.println(java.time.LocalDate.of(2024, 2, 29).plusDays(1));
        System.out.println(java.time.Instant.ofEpochSecond(42));
    }
}

class NativeLocale {
    public static void main(String[] args) {
        java.util.Locale loc = java.util.Locale.forLanguageTag("de-DE");
        System.out.println(loc.toLanguageTag());
        System.out.println(java.text.NumberFormat.getInstance(loc).format(1234.5));
    }
}

class NativeRegex {
    public static void main(String[] args) {
        java.util.regex.Matcher m = java.util.regex.Pattern.compile("([a-z]+)([0-9]+)").matcher("test42");
        if (m.matches()) System.out.println(m.group(2));
    }
}

class NativeTools {
    public static void main(String[] args) {
        javax.tools.JavaCompiler compiler = javax.tools.ToolProvider.getSystemJavaCompiler();
        System.out.println(compiler.isSupportedOption("-source"));
        System.out.println(compiler.isSupportedOption("-parameters"));
    }
}
