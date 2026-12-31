// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.ByteArrayInputStream;
import java.lang.reflect.Proxy;
import java.util.ServiceLoader;
import javax.sound.sampled.*;
import javax.sound.sampled.AudioFormat.Encoding;
import javax.sound.sampled.spi.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SampleProviderTest {
    static class Converter extends FormatConversionProvider {
        final FormatConversionProvider provider;
        Converter(FormatConversionProvider provider) { super(); this.provider = provider; }
        public Encoding[] getSourceEncodings() { return provider.getSourceEncodings(); }
        public Encoding[] getTargetEncodings() { return provider.getTargetEncodings(); }
        public Encoding[] getTargetEncodings(AudioFormat source) { return provider.getTargetEncodings(source); }
        public AudioFormat[] getTargetFormats(Encoding encoding, AudioFormat source) {
            return provider.getTargetFormats(encoding, source);
        }
        public AudioInputStream getAudioInputStream(Encoding encoding, AudioInputStream input) {
            return provider.getAudioInputStream(encoding, input);
        }
        public AudioInputStream getAudioInputStream(AudioFormat target, AudioInputStream input) {
            return provider.getAudioInputStream(target, input);
        }
    }

    @Test void conversionReversesBytesWithinEachFrame() throws Exception {
        var source = new AudioFormat(8000, 16, 1, true, false);
        var target = new AudioFormat(8000, 16, 1, true, true);
        var converter = ServiceLoader.load(FormatConversionProvider.class).stream()
                .map(p -> new Converter(p.get())).filter(c -> c.isConversionSupported(target, source))
                .findFirst().orElseThrow();
        assertTrue(converter.isSourceEncodingSupported(Encoding.PCM_SIGNED));
        assertTrue(converter.isConversionSupported(Encoding.PCM_SIGNED, source));
        assertFalse(converter.isConversionSupported(new Encoding("unknown"), source));
        var bytes = new ByteArrayInputStream(new byte[]{0, 1, 2, 3});
        try (var input = new AudioInputStream(bytes, source, 2);
             var output = converter.getAudioInputStream(target, input)) {
            assertTrue(target.matches(output.getFormat()));
            assertArrayEquals(new byte[]{1, 0, 3, 2}, output.readAllBytes());
        }
    }

    static class Device extends Mixer.Info {
        Device() { super("loop", "fixture", "single input", "1"); }
    }

    static class Loopback extends MixerProvider {
        final Device device = new Device();
        Loopback() { super(); }
        public Mixer.Info[] getMixerInfo() { return new Mixer.Info[]{device}; }
        public Mixer getMixer(Mixer.Info info) {
            if (!isMixerSupported(info)) throw new IllegalArgumentException();
            return (Mixer) Proxy.newProxyInstance(getClass().getClassLoader(), new Class<?>[]{Mixer.class},
                    (proxy, method, args) -> {
                        if (!method.getName().equals("getLine")) throw new AssertionError(method);
                        var port = Port.Info.LINE_IN;
                        if (!((Line.Info) args[0]).matches(port)) throw new IllegalArgumentException();
                        return Proxy.newProxyInstance(getClass().getClassLoader(), new Class<?>[]{port.getLineClass()},
                                (line, operation, params) -> switch (operation.getName()) {
                                    case "getLineInfo" -> port;
                                    case "isOpen" -> false;
                                    default -> throw new AssertionError(operation);
                                });
                    });
        }
    }

    @Test void descriptorIdentitySelectsTheMixerAndDirectionSelectsThePort() throws Exception {
        MixerProvider provider = new Loopback();
        var info = provider.getMixerInfo()[0];
        assertTrue(provider.isMixerSupported(info));
        assertFalse(provider.isMixerSupported(new Device()));
        var mixer = provider.getMixer(info);
        assertThrows(IllegalArgumentException.class, () -> mixer.getLine(Port.Info.LINE_OUT));
        var line = mixer.getLine(Port.Info.LINE_IN);
        var port = InvocationEvidence.observed(Port.class, line);
        assertTrue(((Port.Info) port.getLineInfo()).isSource());
        assertFalse(port.isOpen());
    }
}
