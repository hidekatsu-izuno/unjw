// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.sound.midi.*;
import javax.sound.sampled.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SynthesizerStateTest {
    private static AudioInputStream open(Synthesizer synth) throws Exception {
        var api = Class.forName("com.sun.media.sound.AudioSynthesizer");
        var method = api.getMethod("openStream", AudioFormat.class, Map.class);
        return (AudioInputStream) method.invoke(synth, null, Map.of("load default soundbank", false));
    }

    @Test void channelControlsAreIndependentAndResetRestoresNeutralValues() throws Exception {
        try (Synthesizer synth = MidiSystem.getSynthesizer(); var stream = open(synth)) {
            assertTrue(synth.isOpen());
            var channels = synth.getChannels();
            MidiChannel first = channels[0];
            MidiChannel second = channels[1];
            first.programChange(2, 42);
            assertEquals(42, first.getProgram());
            first.programChange(17);
            assertEquals(17, first.getProgram());
            assertEquals(0, second.getProgram());
            first.setPitchBend(11000);
            first.setChannelPressure(45);
            first.setPolyPressure(64, 70);
            first.controlChange(1, 83);
            assertEquals(11000, first.getPitchBend());
            assertEquals(45, first.getChannelPressure());
            assertEquals(70, first.getPolyPressure(64));
            assertEquals(83, first.getController(1));
            assertEquals(0, second.getController(1));
            first.resetAllControllers();
            assertEquals(8192, first.getPitchBend());
            assertEquals(0, first.getChannelPressure());
            assertEquals(0, first.getPolyPressure(64));
            assertEquals(0, first.getController(1));
            assertEquals(17, first.getProgram());
        }
    }

    @Test void channelModeAndSoloFlagsCanBeRestoredWithoutAPlaybackDevice() throws Exception {
        try (Synthesizer synth = MidiSystem.getSynthesizer(); var stream = open(synth)) {
            MidiChannel input = synth.getChannels()[0];
            input.setMute(true);
            assertTrue(input.getMute());
            input.setMute(false);
            input.setSolo(true);
            assertTrue(input.getSolo());
            assertFalse(input.getMute());
            input.setSolo(false);
            assertFalse(input.getSolo());
            input.setMono(true);
            assertTrue(input.getMono());
            input.setMono(false);
            assertFalse(input.getMono());
            input.setOmni(true);
            assertFalse(input.getOmni());
            assertFalse(input.localControl(true));
        }
    }

    @Test void loadedPatchesCanBeRemappedAndUnloadedInGroups() throws Exception {
        try (Synthesizer synth = MidiSystem.getSynthesizer(); var stream = open(synth)) {
            Soundbank bank = synth.getDefaultSoundbank();
            assertNotNull(bank);
            assertTrue(synth.isSoundbankSupported(bank));
            assertTrue(synth.getAvailableInstruments().length >= 2);
            Instrument a = bank.getInstrument(new Patch(0, 0));
            Instrument b = bank.getInstrument(new Patch(0, 1));
            assertTrue(synth.loadInstrument(a));
            assertEquals(1, synth.getLoadedInstruments().length);
            assertTrue(synth.loadInstrument(b));
            assertTrue(synth.remapInstrument(a, b));
            assertEquals(2, synth.getLoadedInstruments().length);
            synth.unloadInstrument(b);
            assertEquals(1, synth.getLoadedInstruments().length);
            synth.unloadAllInstruments(bank);
            assertEquals(0, synth.getLoadedInstruments().length);
            Patch[] patches = {a.getPatch(), b.getPatch()};
            assertTrue(synth.loadInstruments(bank, patches));
            assertEquals(2, synth.getLoadedInstruments().length);
            synth.unloadInstruments(bank, patches);
            assertEquals(0, synth.getLoadedInstruments().length);
            assertTrue(synth.loadAllInstruments(bank));
            assertEquals(bank.getInstruments().length, synth.getLoadedInstruments().length);
        }
    }

    @Test void voiceStatusReflectsKeyReleaseAndImmediateSilencing() throws Exception {
        try (Synthesizer synth = MidiSystem.getSynthesizer(); var stream = open(synth)) {
            assertTrue(synth.loadInstrument(synth.getDefaultSoundbank().getInstrument(new Patch(0, 0))));
            MidiChannel channel = synth.getChannels()[0];
            channel.noteOn(60, 50);
            assertTrue(Arrays.stream(synth.getVoiceStatus()).anyMatch(v -> v.active && v.note == 60));
            var status = Arrays.stream(synth.getVoiceStatus()).filter(v -> v.active).findFirst().orElseThrow();
            assertEquals(0, status.channel);
            assertEquals(0, status.bank);
            assertEquals(channel.getProgram(), status.program);
            int initialVolume = status.volume;
            assertTrue(initialVolume >= 0 && initialVolume <= 127);
            status.volume = -1;
            assertEquals(initialVolume, Arrays.stream(synth.getVoiceStatus()).filter(v -> v.active)
                    .findFirst().orElseThrow().volume);
            channel.allSoundOff();
            stream.readNBytes(16384);
            assertFalse(Arrays.stream(synth.getVoiceStatus()).anyMatch(v -> v.active));
            // Key release may leave the voice active for its release envelope.
            for (int mode = 0; mode < 4; mode++) {
                channel.noteOn(60, 50);
                stream.readNBytes(4096);
                switch (mode) {
                    case 0 -> channel.noteOff(60, 12);
                    case 1 -> channel.noteOff(60);
                    case 2 -> channel.noteOn(60, 0);
                    default -> channel.allNotesOff();
                }
                for (int i = 0; i < 100 && Arrays.stream(synth.getVoiceStatus()).anyMatch(v -> v.active); i++) {
                    stream.readNBytes(16384);
                }
                assertFalse(Arrays.stream(synth.getVoiceStatus()).anyMatch(v -> v.active), "mode " + mode);
            }
        }
    }
}
