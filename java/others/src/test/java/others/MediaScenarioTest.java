// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class MediaScenarioTest {

    @Test
    void caseIIOImageHasRaster27837() throws Exception {
        javax.imageio.IIOImage value = new javax.imageio.IIOImage(new java.awt.image.BufferedImage(2,2,2),null,null);
        assertEquals(false, value.hasRaster());
    }

    @Test
    void caseIIOImageGetRaster27838() throws Exception {
        javax.imageio.IIOImage value = new javax.imageio.IIOImage(new java.awt.image.BufferedImage(2,2,2),null,null);
        assertNull(value.getRaster());
    }

    @Test
    void caseIIOImageGetThumbnail27841() throws Exception {
        javax.imageio.IIOImage value = new javax.imageio.IIOImage(new java.awt.image.BufferedImage(2,2,2),null,null);
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.getThumbnail(1));
    }

    @Test
    void caseIIOImageGetThumbnails27842() throws Exception {
        javax.imageio.IIOImage value = new javax.imageio.IIOImage(new java.awt.image.BufferedImage(2,2,2),null,null);
        assertNull(value.getThumbnails());
    }

    @Test
    void caseIIOImageSetThumbnails27843() throws Exception {
        javax.imageio.IIOImage value = new javax.imageio.IIOImage(new java.awt.image.BufferedImage(2,2,2),null,null);
            value.setThumbnails(java.util.List.of());
        assertEquals("[]", value.getThumbnails().toString());
    }

    @Test
    void caseIIOImageGetMetadata27844() throws Exception {
        javax.imageio.IIOImage value = new javax.imageio.IIOImage(new java.awt.image.BufferedImage(2,2,2),null,null);
        assertNull(value.getMetadata());
    }

    @Test
    void caseIIOParamGetDestinationType27868() throws Exception {
        javax.imageio.IIOParam value = new javax.imageio.ImageReadParam();
        assertNull(value.getDestinationType());
    }

    @Test
    void caseIIOParamGetController27872() throws Exception {
        javax.imageio.IIOParam value = new javax.imageio.ImageReadParam();
        assertNull(value.getController());
    }

    @Test
    void caseImageReadParamCanSetSourceRenderSize27923() throws Exception {
        javax.imageio.ImageReadParam value = new javax.imageio.ImageReadParam();
        assertEquals(false, value.canSetSourceRenderSize());
    }

    @Test
    void caseImageReaderIsRandomAccessEasy27958() throws Exception {
        javax.imageio.ImageReader value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        assertEquals(false, value.isRandomAccessEasy(1));
    }

    @Test
    void caseImageReaderGetAspectRatio27959() throws Exception {
        javax.imageio.ImageReader value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> value.getAspectRatio(1));
    }

    @Test
    void caseImageReaderCanReadRaster27971() throws Exception {
        javax.imageio.ImageReader value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        assertEquals(false, value.canReadRaster());
    }

    @Test
    void caseImageReaderReaderSupportsThumbnails27981() throws Exception {
        javax.imageio.ImageReader value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        assertEquals(false, value.readerSupportsThumbnails());
    }

    @Test
    void caseImageReaderHasThumbnails27982() throws Exception {
        javax.imageio.ImageReader value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        assertEquals(false, value.hasThumbnails(1));
    }

    @Test
    void caseImageReaderReadThumbnail27986() throws Exception {
        javax.imageio.ImageReader value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        assertThrows(java.lang.UnsupportedOperationException.class, () -> value.readThumbnail(1, 1));
    }

    @Test
    void caseImageWriterGetDefaultStreamMetadata28117() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertNull(value.getDefaultStreamMetadata(new javax.imageio.ImageWriteParam(Locale.ROOT)));
    }

    @Test
    void caseImageWriterCanWriteRasters28123() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertEquals(false, value.canWriteRasters());
    }

    @Test
    void caseImageWriterCanWriteSequence28127() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertEquals(false, value.canWriteSequence());
    }

    @Test
    void caseImageWriterCanReplaceStreamMetadata28131() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canReplaceStreamMetadata());
    }

    @Test
    void caseImageWriterCanReplaceImageMetadata28133() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canReplaceImageMetadata(1));
    }

    @Test
    void caseImageWriterCanInsertImage28135() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canInsertImage(1));
    }

    @Test
    void caseImageWriterCanRemoveImage28137() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canRemoveImage(1));
    }

    @Test
    void caseImageWriterCanWriteEmpty28139() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canWriteEmpty());
    }

    @Test
    void caseImageWriterCanInsertEmpty28142() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canInsertEmpty(1));
    }

    @Test
    void caseImageWriterCanReplacePixels28145() throws Exception {
        javax.imageio.ImageWriter value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next();
        assertThrows(java.lang.IllegalStateException.class, () -> value.canReplacePixels(1));
    }

    @Test
    void caseIIOMetadataFormatCanNodeAppear28264() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertEquals(true, value.canNodeAppear("Chroma", javax.imageio.ImageTypeSpecifier.createFromBufferedImageType(2)));
    }

    @Test
    void caseIIOMetadataFormatGetElementMinChildren28265() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getElementMinChildren("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetElementMaxChildren28266() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getElementMaxChildren("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetChildPolicy28268() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertEquals(2, value.getChildPolicy("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetAttributeValueType28271() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAttributeValueType("Chroma", "Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetAttributeDataType28272() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAttributeDataType("Chroma", "Chroma"));
    }

    @Test
    void caseIIOMetadataFormatIsAttributeRequired28273() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.isAttributeRequired("Chroma", "Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetAttributeDefaultValue28274() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAttributeDefaultValue("Chroma", "Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetAttributeListMinLength28278() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAttributeListMinLength("Chroma", "Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetAttributeListMaxLength28279() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAttributeListMaxLength("Chroma", "Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetAttributeDescription28280() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getAttributeDescription("Chroma", "Chroma", Locale.US));
    }

    @Test
    void caseIIOMetadataFormatGetObjectValueType28281() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertEquals(0, value.getObjectValueType("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectClass28282() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectClass("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectDefaultValue28283() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectDefaultValue("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectEnumerations28284() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectEnumerations("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectMinValue28285() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectMinValue("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectMaxValue28286() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectMaxValue("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectArrayMinLength28287() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectArrayMinLength("Chroma"));
    }

    @Test
    void caseIIOMetadataFormatGetObjectArrayMaxLength28288() throws Exception {
        javax.imageio.metadata.IIOMetadataFormat value = javax.imageio.metadata.IIOMetadataFormatImpl.getStandardFormatInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getObjectArrayMaxLength("Chroma"));
    }

    @Test
    void caseIIOMetadataNodeGetOwnerDocument28351() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertNull(value.getOwnerDocument());
    }

    @Test
    void caseIIOMetadataNodeIsSupported28359() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertEquals(false, value.isSupported("one", "one"));
    }

    @Test
    void caseIIOMetadataNodeGetNamespaceURI28360() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertNull(value.getNamespaceURI());
    }

    @Test
    void caseIIOMetadataNodeGetPrefix28361() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertNull(value.getPrefix());
    }

    @Test
    void caseIIOMetadataNodeGetAttributeNS28366() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertEquals("", value.getAttributeNS("one", "one"));
    }

    @Test
    void caseIIOMetadataNodeGetAttributeNode28371() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertNull(value.getAttributeNode("one"));
    }

    @Test
    void caseIIOMetadataNodeHasAttributeNS28380() throws Exception {
        javax.imageio.metadata.IIOMetadataNode value = new javax.imageio.metadata.IIOMetadataNode("test");
        assertEquals(false, value.hasAttributeNS("one", "one"));
    }

    @Test
    void caseJPEGImageReadParamGetDCHuffmanTables28421() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageReadParam value = new javax.imageio.plugins.jpeg.JPEGImageReadParam();
        assertNull(value.getDCHuffmanTables());
    }

    @Test
    void caseJPEGImageReadParamGetACHuffmanTables28422() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageReadParam value = new javax.imageio.plugins.jpeg.JPEGImageReadParam();
        assertNull(value.getACHuffmanTables());
    }

    @Test
    void caseJPEGImageWriteParamIsCompressionLossless28426() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageWriteParam value = new javax.imageio.plugins.jpeg.JPEGImageWriteParam(Locale.US);
        assertThrows(java.lang.IllegalStateException.class, () -> value.isCompressionLossless());
    }

    @Test
    void caseJPEGImageWriteParamGetCompressionQualityDescriptions28427() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageWriteParam value = new javax.imageio.plugins.jpeg.JPEGImageWriteParam(Locale.US);
        assertThrows(java.lang.IllegalStateException.class, () -> value.getCompressionQualityDescriptions());
    }

    @Test
    void caseJPEGImageWriteParamGetCompressionQualityValues28428() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageWriteParam value = new javax.imageio.plugins.jpeg.JPEGImageWriteParam(Locale.US);
        assertThrows(java.lang.IllegalStateException.class, () -> value.getCompressionQualityValues());
    }

    @Test
    void caseJPEGImageWriteParamGetQTables28432() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageWriteParam value = new javax.imageio.plugins.jpeg.JPEGImageWriteParam(Locale.US);
        assertNull(value.getQTables());
    }

    @Test
    void caseJPEGImageWriteParamGetACHuffmanTables28434() throws Exception {
        javax.imageio.plugins.jpeg.JPEGImageWriteParam value = new javax.imageio.plugins.jpeg.JPEGImageWriteParam(Locale.US);
        assertNull(value.getACHuffmanTables());
    }

    @Test
    void caseTIFFTagGetNumber28918() throws Exception {
        javax.imageio.plugins.tiff.TIFFTag value = new javax.imageio.plugins.tiff.TIFFTag("Sample",99,16);
        assertEquals(99, value.getNumber());
    }

    @Test
    void caseTIFFTagIsDataTypeOK28921() throws Exception {
        javax.imageio.plugins.tiff.TIFFTag value = new javax.imageio.plugins.tiff.TIFFTag("Sample",99,16);
        assertEquals(false, value.isDataTypeOK(1));
    }

    @Test
    void caseImageReaderSpiGetInputTypes28971() throws Exception {
        javax.imageio.spi.ImageReaderSpi value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next().getOriginatingProvider();
        assertEquals("[[interface javax.imageio.stream.ImageInputStream]]", java.util.Arrays.deepToString(new Object[]{value.getInputTypes()}));
    }

    @Test
    void caseImageReaderSpiCanDecodeInput28972() throws Exception {
        javax.imageio.spi.ImageReaderSpi value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next().getOriginatingProvider();
        assertEquals(false, value.canDecodeInput("one"));
    }

    @Test
    void caseImageReaderSpiGetImageWriterSpiNames28976() throws Exception {
        javax.imageio.spi.ImageReaderSpi value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next().getOriginatingProvider();
        assertEquals("[[com.sun.imageio.plugins.png.PNGImageWriterSpi]]", java.util.Arrays.deepToString(new Object[]{value.getImageWriterSpiNames()}));
    }

    @Test
    void caseImageReaderWriterSpiGetPluginClassName28997() throws Exception {
        var reader = javax.imageio.ImageIO.getImageReadersByFormatName("png").next();
        try {
            javax.imageio.spi.ImageReaderWriterSpi value = reader.getOriginatingProvider();
            assertEquals(reader.getClass().getName(), value.getPluginClassName());
        } finally {
            reader.dispose();
        }
    }

    @Test
    void caseImageReaderWriterSpiGetExtraStreamMetadataFormatNames29000() throws Exception {
        javax.imageio.spi.ImageReaderWriterSpi value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next().getOriginatingProvider();
        assertNull(value.getExtraStreamMetadataFormatNames());
    }

    @Test
    void caseImageReaderWriterSpiGetExtraImageMetadataFormatNames29003() throws Exception {
        javax.imageio.spi.ImageReaderWriterSpi value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next().getOriginatingProvider();
        assertNull(value.getExtraImageMetadataFormatNames());
    }

    @Test
    void caseImageReaderWriterSpiGetStreamMetadataFormat29004() throws Exception {
        javax.imageio.spi.ImageReaderWriterSpi value = javax.imageio.ImageIO.getImageReadersByFormatName("png").next().getOriginatingProvider();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getStreamMetadataFormat("one"));
    }

    @Test
    void caseImageWriterSpiIsFormatLossless29018() throws Exception {
        javax.imageio.spi.ImageWriterSpi value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next().getOriginatingProvider();
        assertEquals(true, value.isFormatLossless());
    }

    @Test
    void caseImageWriterSpiGetOutputTypes29019() throws Exception {
        javax.imageio.spi.ImageWriterSpi value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next().getOriginatingProvider();
        assertEquals("[[interface javax.imageio.stream.ImageOutputStream]]", java.util.Arrays.deepToString(new Object[]{value.getOutputTypes()}));
    }

    @Test
    void caseImageWriterSpiGetImageReaderSpiNames29025() throws Exception {
        javax.imageio.spi.ImageWriterSpi value = javax.imageio.ImageIO.getImageWritersByFormatName("png").next().getOriginatingProvider();
        assertEquals("[[com.sun.imageio.plugins.png.PNGImageReaderSpi]]", java.util.Arrays.deepToString(new Object[]{value.getImageReaderSpiNames()}));
    }

    @Test
    void caseMidiEventSetTick30507() throws Exception {
        javax.sound.midi.MidiEvent value = new javax.sound.midi.MidiEvent(new javax.sound.midi.ShortMessage(),42);
            value.setTick(1L);
        assertEquals(1L, value.getTick());
    }

    @Test
    void caseMidiFileFormatGetDivisionType30519() throws Exception {
        javax.sound.midi.MidiFileFormat value = new javax.sound.midi.MidiFileFormat(1,0,24,64,1000L);
        assertEquals(0.0f, value.getDivisionType());
    }

    @Test
    void caseMidiFileFormatGetMicrosecondLength30522() throws Exception {
        javax.sound.midi.MidiFileFormat value = new javax.sound.midi.MidiFileFormat(1,0,24,64,1000L);
        assertEquals(1000L, value.getMicrosecondLength());
    }

    @Test
    void caseMidiFileFormatProperties30523() throws Exception {
        javax.sound.midi.MidiFileFormat value = new javax.sound.midi.MidiFileFormat(1,0,24,64,1000L);
        assertEquals(0, value.properties().size());
    }

    @Test
    void caseSequenceGetPatchList30585() throws Exception {
        javax.sound.midi.Sequence value = new javax.sound.midi.Sequence(0,24,1);
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getPatchList()}));
    }

    @Test
    void caseAudioFileFormatGetByteLength30763() throws Exception {
        javax.sound.sampled.AudioFileFormat value = new javax.sound.sampled.AudioFileFormat(javax.sound.sampled.AudioFileFormat.Type.WAVE,new javax.sound.sampled.AudioFormat(44100f,16,2,true,false),42);
        assertEquals(-1, value.getByteLength());
    }

    @Test
    void caseAudioFileFormatGetFrameLength30765() throws Exception {
        javax.sound.sampled.AudioFileFormat value = new javax.sound.sampled.AudioFileFormat(javax.sound.sampled.AudioFileFormat.Type.WAVE,new javax.sound.sampled.AudioFormat(44100f,16,2,true,false),42);
        assertEquals(42, value.getFrameLength());
    }

    @Test
    void caseAudioFileFormatProperties30766() throws Exception {
        javax.sound.sampled.AudioFileFormat value = new javax.sound.sampled.AudioFileFormat(javax.sound.sampled.AudioFileFormat.Type.WAVE,new javax.sound.sampled.AudioFormat(44100f,16,2,true,false),42);
        assertEquals(0, value.properties().size());
    }

    @Test
    void caseDataLineInfoGetMinBufferSize30922() throws Exception {
        javax.sound.sampled.DataLine.Info value = new javax.sound.sampled.DataLine.Info(javax.sound.sampled.Clip.class,new javax.sound.sampled.AudioFormat(44100f,16,2,true,false));
        assertEquals(-1, value.getMinBufferSize());
    }

    @Test
    void caseDataLineInfoGetMaxBufferSize30923() throws Exception {
        javax.sound.sampled.DataLine.Info value = new javax.sound.sampled.DataLine.Info(javax.sound.sampled.Clip.class,new javax.sound.sampled.AudioFormat(44100f,16,2,true,false));
        assertEquals(-1, value.getMaxBufferSize());
    }

    @Test
    void caseLineInfoGetLineClass30973() throws Exception {
        javax.sound.sampled.Line.Info value = new javax.sound.sampled.Line.Info(javax.sound.sampled.Clip.class);
        assertEquals(javax.sound.sampled.Clip.class, value.getLineClass());
    }

    @Test
    void casePortInfoGetName31028() throws Exception {
        javax.sound.sampled.Port.Info value = javax.sound.sampled.Port.Info.MICROPHONE;
        assertEquals("MICROPHONE", value.getName());
    }

    @Test
    void casePortInfoIsSource31029() throws Exception {
        javax.sound.sampled.Port.Info value = javax.sound.sampled.Port.Info.MICROPHONE;
        assertEquals(true, value.isSource());
    }

    @Test
    void casePortInfoEquals31031() throws Exception {
        javax.sound.sampled.Port.Info value = javax.sound.sampled.Port.Info.MICROPHONE;
        assertEquals(false, value.equals("one"));
    }
}
