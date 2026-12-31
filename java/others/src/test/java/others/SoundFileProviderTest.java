// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.net.URL;
import javax.sound.midi.spi.SoundbankReader;
import javax.sound.sampled.AudioFileFormat.Type;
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

    static class MidiInput extends MidiFileReader {
        final MidiFileReader provider;
        MidiInput(MidiFileReader provider) { super(); this.provider = provider; }
        public MidiFileFormat getMidiFileFormat(File source) throws IOException, InvalidMidiDataException {
            return provider.getMidiFileFormat(source);
        }
        public MidiFileFormat getMidiFileFormat(URL source) throws IOException, InvalidMidiDataException {
            return provider.getMidiFileFormat(source);
        }
        public MidiFileFormat getMidiFileFormat(InputStream source) throws IOException, InvalidMidiDataException {
            return provider.getMidiFileFormat(source);
        }
        public Sequence getSequence(File source) throws IOException, InvalidMidiDataException {
            return provider.getSequence(source);
        }
        public Sequence getSequence(URL source) throws IOException, InvalidMidiDataException {
            return provider.getSequence(source);
        }
        public Sequence getSequence(InputStream source) throws IOException, InvalidMidiDataException {
            return provider.getSequence(source);
        }
    }

    static class MidiOutput extends MidiFileWriter {
        final MidiFileWriter provider;
        MidiOutput(MidiFileWriter provider) { super(); this.provider = provider; }
        public int[] getMidiFileTypes() { return provider.getMidiFileTypes(); }
        public int[] getMidiFileTypes(Sequence input) { return provider.getMidiFileTypes(input); }
        public int write(Sequence input, int type, File output) throws IOException {
            return provider.write(input, type, output);
        }
        public int write(Sequence input, int type, OutputStream output) throws IOException {
            return provider.write(input, type, output);
        }
    }

    static class WaveInput extends AudioFileReader {
        final AudioFileReader provider;
        WaveInput(AudioFileReader provider) { super(); this.provider = provider; }
        public AudioFileFormat getAudioFileFormat(File source) throws IOException, UnsupportedAudioFileException {
            return provider.getAudioFileFormat(source);
        }
        public AudioFileFormat getAudioFileFormat(URL source) throws IOException, UnsupportedAudioFileException {
            return provider.getAudioFileFormat(source);
        }
        public AudioFileFormat getAudioFileFormat(InputStream source) throws IOException, UnsupportedAudioFileException {
            return provider.getAudioFileFormat(source);
        }
        public AudioInputStream getAudioInputStream(File source) throws IOException, UnsupportedAudioFileException {
            return provider.getAudioInputStream(source);
        }
        public AudioInputStream getAudioInputStream(URL source) throws IOException, UnsupportedAudioFileException {
            return provider.getAudioInputStream(source);
        }
        public AudioInputStream getAudioInputStream(InputStream source) throws IOException, UnsupportedAudioFileException {
            return provider.getAudioInputStream(source);
        }
    }

    static class WaveOutput extends AudioFileWriter {
        final AudioFileWriter provider;
        WaveOutput(AudioFileWriter provider) { super(); this.provider = provider; }
        public Type[] getAudioFileTypes() { return provider.getAudioFileTypes(); }
        public Type[] getAudioFileTypes(AudioInputStream input) { return provider.getAudioFileTypes(input); }
        public int write(AudioInputStream input, Type type, File output) throws IOException {
            return provider.write(input, type, output);
        }
        public int write(AudioInputStream input, Type type, OutputStream output) throws IOException {
            return provider.write(input, type, output);
        }
    }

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
        MidiFileWriter writer = new MidiOutput(ServiceLoader.load(MidiFileWriter.class).stream().map(ServiceLoader.Provider::get)
                .filter(w -> w.isFileTypeSupported(1, data)).findFirst().orElseThrow());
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
        MidiFileReader reader = new MidiInput(ServiceLoader.load(MidiFileReader.class).findFirst().orElseThrow());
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
        AudioFileWriter writer = new WaveOutput(ServiceLoader.load(AudioFileWriter.class).stream().map(ServiceLoader.Provider::get)
                .filter(w -> w.isFileTypeSupported(WAVE, input())).findFirst().orElseThrow());
        assertTrue(writer.isFileTypeSupported(WAVE));
        assertTrue(Arrays.asList(writer.getAudioFileTypes()).contains(WAVE));
        assertTrue(Arrays.asList(writer.getAudioFileTypes(input())).contains(WAVE));
        var bytes = new ByteArrayOutputStream();
        assertEquals(length, writer.write(input(), WAVE, bytes));
        assertEquals(length, writer.write(input(), WAVE, file));
        for (AudioFileReader provider : ServiceLoader.load(AudioFileReader.class)) {
            AudioFileReader reader = new WaveInput(provider);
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

    @Test void switchingFromMonoToStereoChangesMatchingAndFrameBoundaries() throws Exception {
        class MutableFormat extends AudioFormat {
            MutableFormat() { super(8000, 8, 1, false, false); }
            void switchToStereo() {
                encoding = Encoding.PCM_SIGNED;
                sampleRate = 16000;
                sampleSizeInBits = 16;
                channels = 2;
                frameSize = 4;
                frameRate = 16000;
                bigEndian = true;
            }
        }
        var format = new MutableFormat();
        var stereo = new AudioFormat(16000, 16, 2, true, true);
        assertFalse(format.matches(stereo));
        format.switchToStereo();
        assertTrue(format.matches(stereo));
        try (var input = new AudioInputStream(new ByteArrayInputStream(new byte[12]), format, 3)) {
            assertEquals(8, input.read(new byte[10]));
            assertEquals(4, input.available());
        }
    }

    @Test void midiDescriptorCanBeFinalizedAfterEncoding() throws Exception {
        class Measured extends MidiFileFormat {
            Measured() { super(0, Sequence.PPQ, 1, UNKNOWN_LENGTH, UNKNOWN_LENGTH); }
            void finish(Sequence sequence, int outputType, int written) {
                type = outputType;
                divisionType = sequence.getDivisionType();
                resolution = sequence.getResolution();
                byteLength = written;
                microsecondLength = sequence.getMicrosecondLength();
            }
        }
        var descriptor = new Measured();
        assertEquals(MidiFileFormat.UNKNOWN_LENGTH, descriptor.getByteLength());
        var data = sequence();
        var bytes = new ByteArrayOutputStream();
        descriptor.finish(data, 1, MidiSystem.write(data, 1, bytes));
        var parsed = MidiSystem.getMidiFileFormat(new ByteArrayInputStream(bytes.toByteArray()));
        assertEquals(parsed.getDivisionType(), descriptor.getDivisionType());
        assertEquals(parsed.getResolution(), descriptor.getResolution());
        assertEquals(parsed.getType(), descriptor.getType());
        assertEquals(bytes.size(), descriptor.getByteLength());
        assertEquals(125000, descriptor.getMicrosecondLength());
    }
    static class Banks extends SoundbankReader {
        Banks() { super(); }
        public Soundbank getSoundbank(URL source) throws IOException, InvalidMidiDataException {
            return MidiSystem.getSoundbank(source);
        }
        public Soundbank getSoundbank(InputStream source) throws IOException, InvalidMidiDataException {
            return MidiSystem.getSoundbank(source);
        }
        public Soundbank getSoundbank(File source) throws IOException, InvalidMidiDataException {
            return MidiSystem.getSoundbank(source);
        }
    }

    static class Alias extends Instrument {
        Alias(Soundbank bank, Patch patch) {
            super(bank, patch, "alias", Instrument.class);
        }
        public Instrument getData() { return getSoundbank().getInstruments()[0]; }
    }

    static class Index extends SoundbankResource {
        Index(Soundbank bank) { super(bank, "index", Instrument[].class); }
        public Instrument[] getData() { return getSoundbank().getInstruments(); }
    }

    @Test void waveImportProvidesAnInstrumentWithALookupPatch() throws Exception {
        var file = folder.resolve("bank.wav").toFile();
        AudioSystem.write(input(), WAVE, file);
        SoundbankReader reader = new Banks();
        try (var bytes = new BufferedInputStream(new FileInputStream(file))) {
            for (var bank : List.of(reader.getSoundbank(bytes), reader.getSoundbank(file),
                    reader.getSoundbank(file.toURI().toURL()))) {
                SoundbankResource resource = new Index(bank);
                assertSame(bank, resource.getSoundbank());
                assertEquals("index", resource.getName());
                var entries = (Instrument[]) resource.getDataClass().cast(resource.getData());
                assertEquals(1, entries.length);
                var patch = entries[0].getPatch();
                assertSame(entries[0], bank.getInstrument(new Patch(patch.getBank(), patch.getProgram())));
                Instrument alias = new Alias(bank, new Patch(7, 12));
                assertEquals(7, alias.getPatch().getBank());
                assertEquals(12, alias.getPatch().getProgram());
                assertSame(entries[0], alias.getDataClass().cast(alias.getData()));
                assertNull(bank.getInstrument(alias.getPatch()));
                assertNull(new Alias(bank, null).getPatch());
            }
        }
    }

    @Test void metadataAndControlMessagesSurviveSerializationInTickOrder() throws Exception {
        var data = sequence();
        data.getTracks()[0].add(new MidiEvent(new ShortMessage(ShortMessage.CONTROL_CHANGE, 2, 7, 0), 1));
        var bytes = new ByteArrayOutputStream();
        MidiSystem.write(data, 1, bytes);
        var track = MidiSystem.getSequence(new ByteArrayInputStream(bytes.toByteArray())).getTracks()[0];
        var received = new ArrayList<String>();
        ControllerEventListener controls = message ->
                received.add(message.getChannel() + "/" + message.getData1() + "/" + message.getData2());
        MetaEventListener metadata = message -> received.add(message.getType() + ":" + message.getData().length);
        for (int i = 0; i < track.size(); i++) {
            var message = track.get(i).getMessage();
            if (message instanceof ShortMessage change && change.getCommand() == ShortMessage.CONTROL_CHANGE)
                controls.controlChange(change);
            if (message instanceof MetaMessage meta) metadata.meta(meta);
        }
        assertEquals(List.of("2/7/0", "1:2", "47:0"), received);
    }
}
