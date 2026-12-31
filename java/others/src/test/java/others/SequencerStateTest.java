// SPDX-License-Identifier: Apache-2.0
package others;

import javax.sound.midi.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SequencerStateTest {
    // Metadata only. No synthesizer, recording device or audio output is connected.
    private Sequence timeline() throws Exception {
        Sequence sequence = new Sequence(Sequence.PPQ, 480, 2);
        var marker = new MetaMessage(6, new byte[]{65}, 1);
        sequence.getTracks()[0].add(new MidiEvent(marker, 480 * 120));
        return sequence;
    }

    @Test void tickAndTimeOffsetsAreConsistentAtDefaultTempo() throws Exception {
        try (Sequencer sequencer = MidiSystem.getSequencer(false)) {
            sequencer.open();
            sequencer.setSequence(timeline());
            sequencer.setMicrosecondPosition(500_000);
            assertEquals(480, sequencer.getTickPosition());
            MidiDevice device = sequencer;
            assertEquals(500_000, device.getMicrosecondPosition());
            var info = device.getDeviceInfo();
            assertFalse(info.getName().isBlank());
            assertEquals(info.getName(), info.toString());
            assertTrue(info.equals(device.getDeviceInfo()));
            assertEquals(info.hashCode(), device.getDeviceInfo().hashCode());
            sequencer.start();
            try {
                assertTrue(sequencer.isRunning());
                assertFalse(sequencer.isRecording());
            } finally {
                sequencer.stop();
            }
            assertFalse(sequencer.isRunning());
        }
    }

    @Test void mutingOneTrackDoesNotChangeSoloStateOfAnother() throws Exception {
        try (Sequencer sequencer = MidiSystem.getSequencer(false)) {
            sequencer.open();
            sequencer.setSequence(timeline());
            sequencer.setTrackMute(0, true);
            sequencer.setTrackSolo(1, true);
            assertTrue(sequencer.getTrackMute(0));
            assertFalse(sequencer.getTrackMute(1));
            assertFalse(sequencer.getTrackSolo(0));
            assertTrue(sequencer.getTrackSolo(1));
            sequencer.setTrackMute(0, false);
            assertTrue(sequencer.getTrackSolo(1));
            assertFalse(sequencer.getTrackMute(0));
        }
    }

    @Test void recordingRequiresATrackFromCurrentSequence() throws Exception {
        try (Sequencer sequencer = MidiSystem.getSequencer(false)) {
            sequencer.open();
            var sequence = timeline();
            sequencer.setSequence(sequence);
            var foreign = timeline().getTracks()[0];
            assertThrows(IllegalArgumentException.class, () -> sequencer.recordEnable(foreign, 0));
            var track = sequence.getTracks()[1];
            sequencer.recordEnable(track, 0);
            sequencer.startRecording();
            try {
                assertTrue(sequencer.isRecording());
                assertTrue(sequencer.isRunning());
                sequencer.stopRecording();
                assertFalse(sequencer.isRecording());
                assertTrue(sequencer.isRunning());
            } finally {
                sequencer.stop();
                sequencer.recordDisable(track);
            }
            assertEquals(1, track.size());
        }
    }

    @Test void controllerSubscriptionsCanBeRemovedIndividually() throws Exception {
        try (Sequencer sequencer = MidiSystem.getSequencer(false)) {
            sequencer.open();
            ControllerEventListener listener = message -> fail("no controller events scheduled");
            assertArrayEquals(new int[]{1, 7},
                    sequencer.addControllerEventListener(listener, new int[]{1, 7}));
            assertArrayEquals(new int[]{7},
                    sequencer.removeControllerEventListener(listener, new int[]{1}));
            assertArrayEquals(new int[0], sequencer.removeControllerEventListener(listener, null));
            MetaEventListener meta = message -> fail("playback not started");
            assertTrue(sequencer.addMetaEventListener(meta));
            sequencer.removeMetaEventListener(meta);
        }
    }
}
