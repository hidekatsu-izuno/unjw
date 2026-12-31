// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.util.Arrays;
import java.util.ServiceLoader;
import javax.sound.sampled.*;
import javax.sound.sampled.spi.FormatConversionProvider;
import org.junit.jupiter.api.Test;
import static javax.sound.sampled.AudioFormat.Encoding.*;
import static org.junit.jupiter.api.Assertions.*;

class SampledControlTest {
    private static class Switch extends BooleanControl {
        Switch() { super(Type.MUTE, false); }
        Switch(Type type) { super(type, true, "enabled", "disabled"); }
    }

    private static class Volume extends FloatControl {
        Volume() { super(Type.VOLUME, 0, 1, 0.25f, 200, 0.5f, "level"); }
    }

    private static class Mode extends EnumControl {
        Mode() { super(new Type("Mode") {}, new String[]{"mono", "stereo"}, "mono"); }
    }

    private static class Group extends CompoundControl {
        Group(Control[] members) { super(new Type("Output") {}, members); }
    }

    @Test
    void switchesAndChoicesRespectLabelsAndAllowedValues() {
        BooleanControl mute = new Switch();
        assertFalse(mute.getValue());
        BooleanControl.Type type = new BooleanControl.Type("Toggle") {};
        BooleanControl toggle = new Switch(type);
        assertEquals("enabled", toggle.getStateLabel(true));
        assertEquals("disabled", toggle.getStateLabel(false));
        assertTrue(toggle.getValue());
        toggle.setValue(false);
        assertTrue(toggle.toString().contains("disabled"));
        assertFalse(type.equals(BooleanControl.Type.MUTE));
        assertEquals(type.hashCode(), toggle.getType().hashCode());
        EnumControl mode = new Mode();
        mode.setValue("stereo");
        assertThrows(IllegalArgumentException.class, () -> mode.setValue("unknown"));
        assertEquals("stereo", mode.getValue());
        assertTrue(mode.toString().contains("stereo"));
        CompoundControl group = new Group(new Control[]{mute, mode});
        group.getMemberControls()[0] = toggle;
        assertSame(mute, group.getMemberControls()[0]);
        assertTrue(group.toString().contains("Output"));
        Control basic = new Control(new Control.Type("Level") {}) {};
        assertTrue(basic.toString().contains("Level"));
    }

    @Test
    void volumeRejectsOutOfRangeChangesWithoutChangingTheCurrentValue() {
        FloatControl volume = new Volume();
        assertEquals(0f, volume.getMinimum());
        assertEquals(1f, volume.getMaximum());
        assertEquals(0.25f, volume.getPrecision());
        assertEquals(200, volume.getUpdatePeriod());
        assertEquals("level", volume.getUnits());
        assertEquals("", volume.getMaxLabel());
        volume.setValue(1f);
        assertThrows(IllegalArgumentException.class, () -> volume.setValue(1.01f));
        assertThrows(IllegalArgumentException.class, () -> volume.setValue(-0.01f));
        assertEquals(1f, volume.getValue());
        assertTrue(volume.toString().contains("level"));
    }

    @Test
    void lineDescriptorsCheckDirectionAndBufferRange() {
        var format = new AudioFormat(8000, 16, 1, true, false);
        DataLine.Info narrow = new DataLine.Info(SourceDataLine.class, format, 1024);
        DataLine.Info wide = new DataLine.Info(SourceDataLine.class, new AudioFormat[]{format}, 256, 2048);
        assertTrue(narrow.matches(wide));
        assertFalse(wide.matches(narrow));
        assertTrue(wide.toString().contains("2048"));
        Line.Info generic = new Line.Info(DataLine.class);
        assertTrue(generic.matches(wide));
        assertTrue(generic.toString().contains("DataLine"));
        Port.Info source = new Port.Info(Port.class, "auxiliary", true);
        Port.Info sink = new Port.Info(Port.class, "auxiliary", false);
        assertFalse(source.matches(sink));
        assertTrue(source.matches(source));
        assertEquals(System.identityHashCode(source), source.hashCode());
    }

    @Test
    void mixerAndReverbDescriptorsExposeTheSuppliedValues() {
        Mixer.Info mixer = new Mixer.Info("sample", "vendor", "description", "1.2") {};
        assertEquals("sample", mixer.getName());
        assertEquals("vendor", mixer.getVendor());
        assertEquals("description", mixer.getDescription());
        assertEquals("1.2", mixer.getVersion());
        assertTrue(mixer.toString().contains("sample"));
        assertFalse(mixer.equals(new Mixer.Info("sample", "vendor", "description", "1.2") {}));
        ReverbType effect = new ReverbType("room", 1000, -3f, 2000, -6f, 4000) {};
        assertEquals("room", effect.getName());
        assertEquals(1000, effect.getEarlyReflectionDelay());
        assertEquals(-3f, effect.getEarlyReflectionIntensity());
        assertEquals(2000, effect.getLateReflectionDelay());
        assertEquals(-6f, effect.getLateReflectionIntensity());
        assertEquals(4000, effect.getDecayTime());
        assertTrue(effect.toString().contains("room"));
        assertFalse(effect.equals(null));
    }

    @Test
    void installedPcmConverterChangesByteOrderWithoutOpeningAMixer() throws IOException {
        var source = new AudioFormat(8000, 16, 1, true, false);
        var target = new AudioFormat(8000, 16, 1, true, true);
        var converter = ServiceLoader.load(FormatConversionProvider.class).stream()
                .map(ServiceLoader.Provider::get)
                .filter(p -> p.isConversionSupported(target, source))
                .findFirst().orElseThrow();
        assertTrue(converter.isSourceEncodingSupported(PCM_SIGNED));
        assertTrue(converter.isTargetEncodingSupported(PCM_SIGNED));
        assertTrue(Arrays.asList(converter.getSourceEncodings()).contains(PCM_SIGNED));
        assertTrue(Arrays.asList(converter.getTargetEncodings()).contains(PCM_SIGNED));
        assertTrue(Arrays.asList(converter.getTargetEncodings(source)).contains(PCM_SIGNED));
        assertTrue(converter.isConversionSupported(PCM_SIGNED, source));
        assertTrue(Arrays.stream(converter.getTargetFormats(PCM_SIGNED, source)).anyMatch(target::matches));
        byte[] frames = {1, 2, 3, 4};
        try (var data = new AudioInputStream(new ByteArrayInputStream(frames), source, 2);
             var converted = converter.getAudioInputStream(target, data)) {
            assertTrue(converted.getFormat().isBigEndian());
            assertArrayEquals(new byte[]{2, 1, 4, 3}, converted.readAllBytes());
        }
        try (var data = new AudioInputStream(new ByteArrayInputStream(frames), source, 2);
             var unchanged = converter.getAudioInputStream(PCM_SIGNED, data)) {
            assertArrayEquals(frames, unchanged.readAllBytes());
        }
    }
}
