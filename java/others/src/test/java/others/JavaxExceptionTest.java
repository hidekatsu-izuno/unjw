// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class JavaxExceptionTest {
    @Test
    void javax_crypto_AEADBadTagException() {
        assertEquals("detail", new javax.crypto.AEADBadTagException("detail").getMessage());
        assertNull(new javax.crypto.AEADBadTagException().getCause());
    }

    @Test
    void javax_crypto_BadPaddingException() {
        assertEquals("detail", new javax.crypto.BadPaddingException("detail").getMessage());
        assertNull(new javax.crypto.BadPaddingException().getCause());
    }

    @Test
    void javax_crypto_ExemptionMechanismException() {
        assertEquals("detail", new javax.crypto.ExemptionMechanismException("detail").getMessage());
        assertNull(new javax.crypto.ExemptionMechanismException().getCause());
    }

    @Test
    void javax_crypto_IllegalBlockSizeException() {
        assertEquals("detail", new javax.crypto.IllegalBlockSizeException("detail").getMessage());
        assertNull(new javax.crypto.IllegalBlockSizeException().getCause());
    }

    @Test
    void javax_crypto_NoSuchPaddingException() {
        assertNull(new javax.crypto.NoSuchPaddingException().getCause());
    }

    @Test
    void javax_crypto_ShortBufferException() {
        assertEquals("detail", new javax.crypto.ShortBufferException("detail").getMessage());
    }

    @Test
    void javax_net_ssl_SSLException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new javax.net.ssl.SSLException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new javax.net.ssl.SSLException(cause).getCause());
    }

    @Test
    void javax_net_ssl_SSLKeyException() {
        assertEquals("detail", new javax.net.ssl.SSLKeyException("detail").getMessage());
    }

    @Test
    void javax_script_ScriptException() {
        assertEquals("detail", new javax.script.ScriptException("detail").getMessage());
    }

    @Test
    void javax_sound_midi_InvalidMidiDataException() {
        assertEquals("detail", new javax.sound.midi.InvalidMidiDataException("detail").getMessage());
    }

    @Test
    void javax_sound_midi_MidiUnavailableException() {
        assertEquals("detail", new javax.sound.midi.MidiUnavailableException("detail").getMessage());
    }

    @Test
    void javax_sound_sampled_LineUnavailableException() {
        assertEquals("detail", new javax.sound.sampled.LineUnavailableException("detail").getMessage());
    }

    @Test
    void javax_sound_sampled_UnsupportedAudioFileException() {
        assertEquals("detail", new javax.sound.sampled.UnsupportedAudioFileException("detail").getMessage());
    }

    @Test
    void javax_sql_rowset_spi_SyncFactoryException() {
        assertEquals("detail", new javax.sql.rowset.spi.SyncFactoryException("detail").getMessage());
    }

    @Test
    void javax_sql_rowset_spi_SyncProviderException() {
        assertEquals("detail", new javax.sql.rowset.spi.SyncProviderException("detail").getMessage());
    }

    @Test
    void javax_transaction_xa_XAException() {
        assertEquals("detail", new javax.transaction.xa.XAException("detail").getMessage());
    }
}
