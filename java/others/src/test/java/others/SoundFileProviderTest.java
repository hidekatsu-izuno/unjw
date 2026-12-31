// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.nio.file.Path;
import java.util.*;
import javax.sound.midi.*;
import javax.sound.midi.spi.MidiFileReader;
import javax.sound.midi.spi.MidiFileWriter;
import javax.sound.sampled.*;
import javax.sound.sampled.spi.AudioFileReader;
import javax.sound.sampled.spi.AudioFileWriter;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static javax.sound.sampled.AudioFileFormat.Type.WAVE;
import static org.junit.jupiter.api.Assertions.*;

class SoundFileProviderTest {
    @TempDir Path folder;

    // Metadata only. No synthesizer, mixer or physical device is opened.
    private static Sequence sequence() throws InvalidMidiDataException {
        Sequence sequence = new Sequence(Sequence.PPQ, 96);
        Track track = sequence.createTrack();
        assertTrue(track.add(new MidiEvent(new MetaMessage(1, new byte[]{65, 66}, 2), 24)));
        return sequence;
    }

    private static void verify(Sequence sequence) {
        assertEquals(96, sequence.getResolution());
        assertEquals(Sequence.PPQ, sequence.getDivisionType());
        assertEquals(24, sequence.getTickLength());
        assertEquals(1, sequence.getTracks().length);
        MetaMessage message = assertInstanceOf(MetaMessage.class, sequence.getTracks()[0].get(0).getMessage());
        assertArrayEquals(new byte[]{65, 66}, message.getData());
    }

    @Test
    void midiFilesKeepMetaEventsAcrossAllInputForms() throws Exception {
        Sequence data = sequence();
        assertTrue(MidiSystem.isFileTypeSupported(1));
        assertTrue(MidiSystem.isFileTypeSupported(1, data));
        assertTrue(Arrays.stream(MidiSystem.getMidiFileTypes()).anyMatch(t -> t == 1));
        var writer = ServiceLoader.load(MidiFileWriter.class).stream().map(ServiceLoader.Provider::get)
                .filter(w -> w.isFileTypeSupported(1, data)).findFirst().orElseThrow();
        assertTrue(writer.isFileTypeSupported(1));
        assertTrue(Arrays.stream(writer.getMidiFileTypes()).anyMatch(t -> t == 1));
        assertTrue(Arrays.stream(writer.getMidiFileTypes(data)).anyMatch(t -> t == 1));
        File file = folder.resolve("sample.mid").toFile();
        var bytes = new ByteArrayOutputStream();
        int length = writer.write(data, 1, bytes);
        assertEquals(length, writer.write(data, 1, file));
        assertEquals(length, bytes.size());
        var url = file.toURI().toURL();
        assertEquals(1, MidiSystem.getMidiFileFormat(url).getType());
        verify(MidiSystem.getSequence(url));
        MidiFileReader reader = ServiceLoader.load(MidiFileReader.class).findFirst().orElseThrow();
        assertEquals(1, reader.getMidiFileFormat(file).getType());
        assertEquals(96, reader.getMidiFileFormat(url).getResolution());
        assertEquals(1, reader.getMidiFileFormat(new ByteArrayInputStream(bytes.toByteArray())).getType());
        verify(reader.getSequence(file));
        verify(reader.getSequence(url));
        verify(reader.getSequence(new ByteArrayInputStream(bytes.toByteArray())));
    }

    private static final byte[] FRAMES = {1, 0, 2, 0, 3, 0, 4, 0};
    private static final AudioFormat FORMAT = new AudioFormat(8000, 16, 1, true, false);

    private static AudioInputStream input() {
        return new AudioInputStream(new ByteArrayInputStream(FRAMES), FORMAT, 4);
    }

    private static void verify(AudioFileFormat descriptor) {
        assertEquals(WAVE, descriptor.getType());
        assertTrue(FORMAT.matches(descriptor.getFormat()));
        assertEquals(4, descriptor.getFrameLength());
    }

    private static void verify(AudioInputStream stream) throws IOException {
        try (stream) {
            assertTrue(FORMAT.matches(stream.getFormat()));
            assertEquals(4, stream.getFrameLength());
            assertArrayEquals(FRAMES, stream.readAllBytes());
        }
    }

    @Test
    void waveFilesKeepPcmFrameBoundaries() throws Exception {
        assertTrue(AudioSystem.isFileTypeSupported(WAVE));
        assertTrue(AudioSystem.isFileTypeSupported(WAVE, input()));
        assertTrue(Arrays.asList(AudioSystem.getAudioFileTypes()).contains(WAVE));
        assertTrue(Arrays.asList(AudioSystem.getAudioFileTypes(input())).contains(WAVE));
        File file = folder.resolve("sample.wav").toFile();
        int length = AudioSystem.write(input(), WAVE, file);
        assertEquals(length, file.length());
        var url = file.toURI().toURL();
        verify(AudioSystem.getAudioFileFormat(file));
        verify(AudioSystem.getAudioFileFormat(url));
        verify(AudioSystem.getAudioInputStream(file));
        verify(AudioSystem.getAudioInputStream(url));
        AudioFileWriter writer = ServiceLoader.load(AudioFileWriter.class).stream().map(ServiceLoader.Provider::get)
                .filter(w -> w.isFileTypeSupported(WAVE, input())).findFirst().orElseThrow();
        assertTrue(writer.isFileTypeSupported(WAVE));
        assertTrue(Arrays.asList(writer.getAudioFileTypes()).contains(WAVE));
        assertTrue(Arrays.asList(writer.getAudioFileTypes(input())).contains(WAVE));
        var bytes = new ByteArrayOutputStream();
        assertEquals(length, writer.write(input(), WAVE, bytes));
        assertEquals(length, writer.write(input(), WAVE, file));
        for (AudioFileReader reader : ServiceLoader.load(AudioFileReader.class)) {
            try {
                verify(reader.getAudioFileFormat(new ByteArrayInputStream(bytes.toByteArray())));
            } catch (UnsupportedAudioFileException unsupported) {
                continue;
            }
            verify(reader.getAudioFileFormat(file));
            verify(reader.getAudioFileFormat(url));
            verify(reader.getAudioInputStream(file));
            verify(reader.getAudioInputStream(url));
            verify(reader.getAudioInputStream(new ByteArrayInputStream(bytes.toByteArray())));
            return;
        }
        fail("No WAVE reader accepted the encoded data");
    }

    @Test
    void formatCopiesMetadataAndSequencingState() throws Exception {
        Map<String, Object> properties = new HashMap<>();
        properties.put("title", "test");
        var midi = new MidiFileFormat(1, Sequence.PPQ, 96, 42, 1000, properties);
        var wave = new AudioFileFormat(WAVE, FORMAT, 4, properties);
        properties.clear();
        assertEquals("test", midi.getProperty("title"));
        assertEquals("test", wave.getProperty("title"));
        var custom = new AudioFileFormat.Type("WAVE", "wav");
        assertEquals("wav", custom.getExtension());
        assertTrue(custom.equals(WAVE));
        assertEquals(WAVE.hashCode(), custom.hashCode());
        assertTrue(wave.toString().contains("WAVE"));
        assertTrue(FORMAT.toString().contains(FORMAT.getEncoding().toString()));

        class Events extends Sequence {
            Events() throws InvalidMidiDataException { super(PPQ, 96); }
            void verifyState() {
                assertEquals(PPQ, divisionType);
                assertEquals(96, resolution);
                Track track = createTrack();
                assertSame(track, tracks.firstElement());
                assertTrue(deleteTrack(track));
                assertTrue(tracks.isEmpty());
            }
        }
        new Events().verifyState();
    }

    @Test
    void framePositionChangesOnlyByCompleteFrames() throws IOException {
        class Frames extends AudioInputStream {
            Frames() { super(new ByteArrayInputStream(FRAMES), FORMAT, 4); }
            void verifyState() throws IOException {
                assertSame(FORMAT, format);
                assertEquals(2, frameSize);
                assertEquals(4, frameLength);
                assertEquals(0, framePos);
                assertEquals(2, read(new byte[3]));
                assertEquals(1, framePos);
                assertEquals(4, skip(5));
                assertEquals(3, framePos);
            }
        }
        try (var frames = new Frames()) {
            frames.verifyState();
        }
    }
}
