// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import javax.sound.sampled.*;
import javax.sound.sampled.spi.MixerProvider;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SoftwareMixerTest {
    private static final AudioFormat PCM = new AudioFormat(44100, 16, 2, true, false);
    private static final Line.Info OUTPUT = new DataLine.Info(SourceDataLine.class, PCM);
    private static final Line.Info INPUT = new DataLine.Info(TargetDataLine.class, PCM);
    private static final Line.Info SAMPLE = new DataLine.Info(Clip.class, PCM);

    private static MixerProvider provider() throws Exception {
        return (MixerProvider) Class.forName("com.sun.media.sound.SoftMixingMixerProvider")
                .getConstructor().newInstance();
    }

    private static AudioInputStream openStream(Mixer mixer) throws Exception {
        return (AudioInputStream) mixer.getClass().getMethod("openStream", AudioFormat.class)
                .invoke(mixer, PCM);
    }

    private static class Alias extends Mixer.Info {
        Alias(Mixer.Info source) {
            super(source.getName(), source.getVendor(), source.getDescription(), source.getVersion());
        }
    }

    @Test void matchingDescriptionsDoNotMakeMixerIdsInterchangeable() throws Exception {
        var provider = provider();
        Mixer.Info id = provider.getMixerInfo()[0];
        Mixer.Info alias = new Alias(id);
        assertEquals(id.toString(), alias.toString());
        assertEquals(System.identityHashCode(alias), alias.hashCode());
        assertTrue(provider.isMixerSupported(id));
        assertFalse(provider.isMixerSupported(alias));
        assertThrows(IllegalArgumentException.class, () -> provider.getMixer(alias));
        assertSame(id, provider.getMixer(id).getMixerInfo());
    }

    @Test void mixerAdvertisesPlaybackOnlyAndRejectsSynchronizedLines() throws Exception {
        try (Mixer mixer = provider().getMixer(null); var stream = openStream(mixer)) {
            assertTrue(mixer.isLineSupported(OUTPUT));
            assertFalse(mixer.isLineSupported(INPUT));
            assertTrue(mixer.getSourceLineInfo().length >= 2);
            assertEquals(1, mixer.getSourceLineInfo(OUTPUT).length);
            assertEquals(0, mixer.getTargetLineInfo().length);
            assertEquals(0, mixer.getTargetLineInfo(INPUT).length);
            assertEquals(0, mixer.getTargetLines().length);
            assertEquals(AudioSystem.NOT_SPECIFIED, mixer.getMaxLines(OUTPUT));
            assertThrows(IllegalArgumentException.class, () -> mixer.getLine(INPUT));
            Line[] pair = {mixer.getLine(OUTPUT), mixer.getLine(SAMPLE)};
            assertFalse(mixer.isSynchronizationSupported(pair, true));
            assertThrows(IllegalArgumentException.class, () -> mixer.synchronize(pair, true));
            assertThrows(IllegalArgumentException.class, () -> mixer.unsynchronize(pair));
        }
    }

    @Test void sourceLineTracksConsumedFramesAndReturnsItsBufferAfterFlush() throws Exception {
        try (Mixer mixer = provider().getMixer(null); var stream = openStream(mixer);
             SourceDataLine source = (SourceDataLine) mixer.getLine(OUTPUT)) {
            source.open(PCM, 4096);
            assertArrayEquals(new Line[]{source}, mixer.getSourceLines());
            DataLine data = source;
            assertTrue(data.getFormat().matches(PCM));
            assertEquals(4096, data.getBufferSize());
            int capacity = data.getBufferSize() * PCM.getFrameSize();
            assertEquals(capacity, data.available());
            byte[] silence = new byte[1024];
            assertThrows(IllegalArgumentException.class, () -> source.write(silence, 0, 3));
            assertEquals(1024, source.write(silence, 0, silence.length));
            assertEquals(capacity - 1024, data.available());
            data.start();
            assertTrue(data.isRunning());
            assertTrue(data.isActive());
            assertEquals(8192, stream.readNBytes(8192).length);
            assertEquals(256, data.getLongFramePosition());
            assertEquals(256, data.getFramePosition());
            assertEquals(256 * 1000000L / 44100, data.getMicrosecondPosition(), 1);
            assertEquals(AudioSystem.NOT_SPECIFIED, data.getLevel());
            assertEquals(capacity, data.available());
            data.stop();
            assertFalse(data.isRunning());
            assertEquals(512, source.write(silence, 0, 512));
            // JDK 25 SoftMixingSourceDataLine returns from drain while bytes remain.
            assertTimeoutPreemptively(java.time.Duration.ofSeconds(2), data::drain);
            assertEquals(capacity - 512, data.available());
            data.flush();
            assertEquals(capacity, data.available());
        }
    }

    @Test void jdk25SoftwareLineAddsAnotherListenerOnRemoval() throws Exception {
        try (Mixer mixer = provider().getMixer(null); var stream = openStream(mixer)) {
            SourceDataLine source = (SourceDataLine) mixer.getLine(OUTPUT);
            Line line = source;
            var events = new ArrayList<LineEvent.Type>();
            LineListener listener = event -> {
                assertSame(line, event.getLine());
                assertEquals(0, event.getFramePosition());
                events.add(event.getType());
            };
            line.addLineListener(listener);
            try {
                source.open(PCM);
                assertTrue(line.isOpen());
                assertEquals(SourceDataLine.class, line.getLineInfo().getLineClass());
                assertTrue(line.getControls().length > 0);
                assertTrue(line.isControlSupported(BooleanControl.Type.MUTE));
                var mute = (BooleanControl) line.getControl(BooleanControl.Type.MUTE);
                mute.setValue(true);
                assertTrue(mute.getValue());
                source.start();
                source.stop();
                line.removeLineListener(listener);
            } finally { line.close(); }
            assertFalse(line.isOpen());
            assertEquals(List.of(LineEvent.Type.OPEN, LineEvent.Type.START, LineEvent.Type.STOP,
                    LineEvent.Type.CLOSE, LineEvent.Type.CLOSE), events);
            assertEquals(0, mixer.getSourceLines().length);
        }
    }

    @Test void clipDurationAndLoopBoundariesUseFramesRatherThanBytes() throws Exception {
        try (Mixer mixer = provider().getMixer(null); var stream = openStream(mixer);
             Clip clip = (Clip) mixer.getLine(SAMPLE)) {
            clip.open(PCM, new byte[17648], 4, 17640);
            assertEquals(4410, clip.getFrameLength());
            assertEquals(100000, clip.getMicrosecondLength());
            clip.setFramePosition(441);
            assertEquals(441, clip.getFramePosition());
            clip.setMicrosecondPosition(20000);
            assertEquals(882, clip.getFramePosition());
            assertThrows(IllegalArgumentException.class, () -> clip.setLoopPoints(100, 10));
            // JDK 25 SoftMixingClip rejects a positive start even for a valid range.
            assertThrows(IllegalArgumentException.class, () -> clip.setLoopPoints(100, 1000));
            clip.setLoopPoints(0, 1000);
            clip.loop(Clip.LOOP_CONTINUOUSLY);
            assertTrue(clip.isRunning());
            stream.readNBytes(32768);
            assertTrue(clip.isRunning());
            clip.stop();
            assertFalse(clip.isRunning());
        }
    }

    @Test void clipOpenedFromStreamStopsAtTheDeclaredFrameCount() throws Exception {
        try (Mixer mixer = provider().getMixer(null); var stream = openStream(mixer);
             Clip clip = (Clip) mixer.getLine(SAMPLE);
             var input = new AudioInputStream(new ByteArrayInputStream(new byte[800]), PCM, 100)) {
            clip.open(input);
            assertEquals(100, clip.getFrameLength());
            assertEquals(0, input.available());
            clip.start();
            stream.readNBytes(8192);
            assertFalse(clip.isRunning());
        }
    }

    @Test void mixerLineOpenIsIdempotentWithAnExistingMemoryStream() throws Exception {
        Mixer mixer = provider().getMixer(null);
        Line line = mixer;
        try (var stream = openStream(mixer)) {
            line.open();
            assertTrue(line.isOpen());
            assertEquals(0, mixer.getSourceLines().length);
        } finally { line.close(); }
        assertFalse(line.isOpen());
    }

    private static class Transition extends LineEvent.Type {
        Transition(String name) { super(name); }
    }

    @Test void listenerRoutesCustomEventsByIdentityAndPreservesPosition() throws Exception {
        LineEvent.Type marker = new Transition("boundary");
        LineEvent.Type duplicate = new Transition("boundary");
        assertFalse(marker.equals(duplicate));
        assertEquals(System.identityHashCode(marker), marker.hashCode());
        var positions = new ArrayList<Long>();
        try (Mixer mixer = provider().getMixer(null)) {
            LineListener listener = event -> {
                assertSame(mixer, event.getLine());
                if (marker.equals(event.getType())) positions.add(event.getFramePosition());
            };
            var event = new LineEvent(mixer, marker, 1L << 34);
            assertTrue(event.toString().contains("boundary"));
            listener.update(event);
            listener.update(new LineEvent(mixer, duplicate, 3));
            assertEquals(List.of(1L << 34), positions);
        }
    }

    @Test void hardwareLookupRejectsUnknownMixersAndUnsupportedEncodings() throws Exception {
        var invented = new Alias(provider().getMixerInfo()[0]);
        var format = new AudioFormat(new AudioFormat.Encoding("others-unsupported"), 44100, 16, 2, 4, 44100, false);
        assertEquals(0, AudioSystem.getSourceLineInfo(new DataLine.Info(SourceDataLine.class, format)).length);
        assertEquals(0, AudioSystem.getTargetLineInfo(new DataLine.Info(TargetDataLine.class, format)).length);
        assertThrows(IllegalArgumentException.class, () -> AudioSystem.getSourceDataLine(format));
        assertThrows(IllegalArgumentException.class, () -> AudioSystem.getTargetDataLine(format));
        assertThrows(IllegalArgumentException.class, () -> AudioSystem.getSourceDataLine(PCM, invented));
        assertThrows(IllegalArgumentException.class, () -> AudioSystem.getTargetDataLine(PCM, invented));
        assertThrows(IllegalArgumentException.class, () -> AudioSystem.getClip(invented));
        if (AudioSystem.getMixerInfo().length == 0) {
            assertThrows(IllegalArgumentException.class, AudioSystem::getClip);
        }
    }
}
