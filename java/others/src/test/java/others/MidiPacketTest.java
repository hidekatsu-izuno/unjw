// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.sound.midi.*;
import javax.sound.midi.spi.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class MidiPacketTest {
    private static class ShortPacket extends ShortMessage {
        ShortPacket(byte[] bytes) { super(bytes); }
        int payload(int status) throws InvalidMidiDataException { return getDataLength(status); }
    }
    private static class RawPacket extends MidiMessage {
        RawPacket(byte[] bytes) { super(bytes); }
        byte[] activeBytes() { return Arrays.copyOf(data, length); }
        void update(byte[] bytes, int count) throws InvalidMidiDataException { setMessage(bytes, count); }
        public Object clone() { return new RawPacket(getMessage()); }
    }
    private static class MetaPacket extends MetaMessage {
        MetaPacket(byte[] bytes) { super(bytes); }
    }
    private static class ExclusivePacket extends SysexMessage {
        ExclusivePacket(byte[] bytes) { super(bytes); }
    }

    @Test void statusControlsTheLengthAndChannelOfTheMessage() throws Exception {
        byte[] buffer = {(byte) 0xb5, 7, 22};
        var packet = new ShortPacket(buffer);
        assertEquals(5, packet.getChannel());
        buffer[0] = (byte) 0xbf;
        assertEquals(15, packet.getChannel());
        assertEquals(2, packet.payload(packet.getStatus()));
        var program = new ShortMessage(0xc3, 42, 17);
        assertEquals(1, packet.payload(program.getStatus()));
        assertArrayEquals(new byte[]{(byte) 0xc3, 42}, program.getMessage());
        var clock = new ShortMessage(ShortMessage.TIMING_CLOCK);
        assertEquals(0, packet.payload(clock.getStatus()));
        assertEquals(1, clock.getLength());
        assertThrows(InvalidMidiDataException.class, () -> packet.payload(0x7f));
        assertThrows(InvalidMidiDataException.class, () -> new ShortMessage(0xb0));
    }

    @Test void replacingRawDataKeepsClonesAndPreviousSnapshotsIndependent() throws Exception {
        var raw = new RawPacket(new byte[]{1, 2, 3});
        MidiMessage original = raw;
        var copy = (MidiMessage) original.clone();
        byte[] update = {7, 8, 9};
        raw.update(update, 2);
        update[0] = 0;
        assertArrayEquals(new byte[]{7, 8}, original.getMessage());
        assertArrayEquals(new byte[]{1, 2, 3}, copy.getMessage());
        assertThrows(IndexOutOfBoundsException.class, () -> raw.update(update, 4));
        assertArrayEquals(new byte[]{7, 8}, raw.activeBytes());
        assertArrayEquals(new byte[]{7, 8}, original.getMessage());
    }

    @Test void systemExclusiveBoundariesSurviveCloningAndPartialReplacement() throws Exception {
        byte[] source = {(byte) 0xf0, 0x7d, 12, (byte) 0xf7};
        var message = new SysexMessage(source, source.length);
        var copy = (SysexMessage) message.clone();
        message.setMessage(new byte[]{(byte) 0xf7, 5, 4}, 2);
        assertArrayEquals(new byte[]{5}, message.getData());
        assertArrayEquals(source, copy.getMessage());
        assertArrayEquals(copy.getData(), new ExclusivePacket(source).getData());
        assertThrows(InvalidMidiDataException.class, () -> message.setMessage(new byte[]{1, 2}, 2));
        assertArrayEquals(new byte[]{5}, message.getData());
    }

    @Test void metadataUsesVariableLengthPayloadHeader() {
        byte[] buffer = new byte[132];
        buffer[0] = (byte) 0xff;
        buffer[1] = 1;
        buffer[2] = (byte) 0x81;
        buffer[131] = 66;
        var message = new MetaPacket(buffer);
        assertEquals(1, message.getType());
        assertEquals(128, message.getData().length);
        assertEquals(66, message.getData()[127]);
    }

    private static class DeviceId extends MidiDevice.Info {
        DeviceId(MidiDevice.Info info) {
            super(info.getName(), info.getVendor(), info.getDescription(), info.getVersion());
        }
    }
    private static class Devices extends MidiDeviceProvider {
        private final MidiDevice synth;
        Devices(MidiDevice synth) { super(); this.synth = synth; }
        public MidiDevice.Info[] getDeviceInfo() { return new MidiDevice.Info[]{synth.getDeviceInfo()}; }
        public MidiDevice getDevice(MidiDevice.Info info) {
            if (!isDeviceSupported(info)) throw new IllegalArgumentException();
            return synth;
        }
    }

    @Test void deviceSelectionUsesProviderIdentityEvenForIdenticalDescriptions() throws Exception {
        try (var synth = MidiSystem.getSynthesizer()) {
            MidiDeviceProvider provider = new Devices(synth);
            var id = provider.getDeviceInfo()[0];
            var other = new DeviceId(id);
            assertTrue(provider.isDeviceSupported(id));
            assertSame(synth, provider.getDevice(id));
            assertFalse(provider.isDeviceSupported(other));
            assertThrows(IllegalArgumentException.class, () -> provider.getDevice(other));
            assertFalse(synth.isOpen());
        }
    }

    private static class Sync extends Sequencer.SyncMode {
        Sync(String label) { super(label); }
    }

    @Test void synchronizationModesWithTheSameLabelRemainDistinctKeys() {
        Sequencer.SyncMode mode = new Sync("local");
        Sequencer.SyncMode other = new Sync("local");
        assertEquals("local", mode.toString());
        assertFalse(mode.equals(other));
        assertEquals(System.identityHashCode(mode), mode.hashCode());
        assertEquals(2, Set.of(mode, other).size());
        try (var sequencer = MidiSystem.getSequencer(false)) {
            var previous = sequencer.getMasterSyncMode();
            sequencer.setMasterSyncMode(mode);
            assertSame(previous, sequencer.getMasterSyncMode());
        } catch (MidiUnavailableException error) {
            fail(error);
        }
    }
}
