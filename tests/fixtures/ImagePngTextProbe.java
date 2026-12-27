import java.awt.image.BufferedImage;
import java.io.*;
import javax.imageio.*;
import javax.imageio.metadata.*;
import javax.imageio.stream.*;
import org.w3c.dom.*;

public class ImagePngTextProbe {
    // RGB with post-IDAT text, gray, indexed, compressed limit, invalid zlib.
    static final String[] DATA = {
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAEnpUWHROb3RlAAB4nEtOTHsJAARoAhQb04TCAAAAD3RFWHRBdXRob3IARnJhbudvaXPOeWT4AAAAJWlUWHRUaXRsZQABAGphAOmhjOWQjQB4nHs2d+OTXWs+zO/ZAQApdAdSf6aIYAAAAAd0RVh0QXV0aG9yAKmuzEgAAAAeaVRYdFRpdGxlAAAAamEA6aGM5ZCNAOOBsuOCieOBjOOBqlfyuEMAAAALSURBVHicY2AAAwAABwABsoas9AAAAAl0RVh0RW5kAGFmdGVygd2smAAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAAAAADRSSBWAAAAEnpUWHROb3RlAAB4nEtOTHsJAARoAhQb04TCAAAAD3RFWHRBdXRob3IARnJhbudvaXPOeWT4AAAAJWlUWHRUaXRsZQABAGphAOmhjOWQjQB4nHs2d+OTXWs+zO/ZAQApdAdSf6aIYAAAAAd0RVh0QXV0aG9yAKmuzEgAAAAeaVRYdFRpdGxlAAAAamEA6aGM5ZCNAOOBsuOCieOBjOOBqlfyuEMAAAALSURBVHicY2BgBAAABAACv3o/SgAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABlBMVEURIjNEVWYg/Au6AAAAEnpUWHROb3RlAAB4nEtOTHsJAARoAhQb04TCAAAAD3RFWHRBdXRob3IARnJhbudvaXPOeWT4AAAAJWlUWHRUaXRsZQABAGphAOmhjOWQjQB4nHs2d+OTXWs+zO/ZAQApdAdSf6aIYAAAAAd0RVh0QXV0aG9yAKmuzEgAAAAeaVRYdFRpdGxlAAAAamEA6aGM5ZCNAOOBsuOCieOBjOOBqlfyuEMAAAALSURBVHicY2BgBAAABAACv3o/SgAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAABHHpUWHROb3RlAAB4nO3BMQEAAADCoGzrX8rfDEABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJwB4G8PfpFq1w0AAAEoaVRYdFRpdGxlAAEAamEA6aGM5ZCNAHic7cExAQAAAMKgbusfyt8MQAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAnAHn0g+7vSt7uwAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAC3pUWHRCYWQAAGJyb2tlbh4FrFMAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        // Modification and creation dates, including post-IDAT, invalid and repeated text.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAB3RJTUUH6AIdDwwes5baPwAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAALXRFWHRDcmVhdGlvbiBUaW1lAFRodSwgMjkgRmViIDIwMjQgMDc6MDg6MDkgKzA5MDBSaRXlAAAAB3RJTUUH6AIdDwwes5baPwAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAL2lUWHRDcmVhdGlvbiBUaW1lAAAAAAAyMDIwLTAxLTAyVDAzOjA0OjA1LjY3OC0wNjowMAUqp+MAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAJ3pUWHRDcmVhdGlvbiBUaW1lAAB4nDMyMDLUNTDSNTINMTCyMjAGABriAzxFz1NRAAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAInRFWHRDcmVhdGlvbiBUaW1lADIwMjMtMDItMjlUMjI6MDA6MDBaoFJsoQAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABlBMVEUAAQIDBAUkTtcmAAAALXRFWHRDcmVhdGlvbiBUaW1lAFRodSwgMjkgRmViIDIwMjQgMDc6MDg6MDkgKzA5MDBSaRXlAAAAB3RJTUUH6AIdDwwes5baPwAAAAtJREFUeJxjYGAEAAAEAAK/ej9KAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAAHdElNRQfoAh0PDB6zlto/AAAALXRFWHRDcmVhdGlvbiBUaW1lAFRodSwgMjkgRmViIDIwMjQgMDc6MDg6MDkgKzA5MDBSaRXlAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAALXRFWHRDcmVhdGlvbiBUaW1lAFRodSwgMjkgRmViIDIwMjQgMDc6MDg6MDkgKzA5MDBSaRXlAAAAInRFWHRDcmVhdGlvbiBUaW1lADIwMjMtMDItMjlUMjI6MDA6MDBaoFJsoQAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAL2lUWHRDcmVhdGlvbiBUaW1lAAAAAAAyMDIwLTAxLTAyVDAzOjA0OjA1LjY3OC0wNjowMAUqp+MAAAAnelRYdENyZWF0aW9uIFRpbWUAAHicMzIwMtQ1MNI1Mg0xMLIyMAYAGuIDPEXPU1EAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        // Gamma, chromaticities and all four sRGB rendering intents.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAABGdBTUEAAYagMeiWXwAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAIGNIUk0AAHomAACAhAAA+gAAAIDoAAB1MAAA6mAAADqYAAAXcJy6UTwAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAABGdBTUEAALGPC/xhBQAAACBjSFJNAAB6JgAAgIQAAPoAAACA6AAAdTAAAOpgAAA6mAAAF3CculE8AAAAAXNSR0IArs4c6QAAAAd0SU1FB+gCHQ8MHrOW2j8AAAAtdEVYdENyZWF0aW9uIFRpbWUAVGh1LCAyOSBGZWIgMjAyNCAwNzowODowOSArMDkwMFJpFeUAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABGdBTUEAALGPC/xhBQAAACBjSFJNAAB6JgAAgIQAAPoAAACA6AAAdTAAAOpgAAA6mAAAF3CculE8AAAAAXNSR0IB2cksfwAAAAd0SU1FB+gCHQ8MHrOW2j8AAAAtdEVYdENyZWF0aW9uIFRpbWUAVGh1LCAyOSBGZWIgMjAyNCAwNzowODowOSArMDkwMFJpFeUAAAAGUExURQABAgMEBSRO1yYAAAALSURBVHicY2BgBAAABAACv3o/SgAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAABGdBTUEAALGPC/xhBQAAACBjSFJNAAB6JgAAgIQAAPoAAACA6AAAdTAAAOpgAAA6mAAAF3CculE8AAAAAXNSR0ICQMB9xQAAAAd0SU1FB+gCHQ8MHrOW2j8AAAAtdEVYdENyZWF0aW9uIFRpbWUAVGh1LCAyOSBGZWIgMjAyNCAwNzowODowOSArMDkwMFJpFeUAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABGdBTUEAALGPC/xhBQAAACBjSFJNAAB6JgAAgIQAAPoAAACA6AAAdTAAAOpgAAA6mAAAF3CculE8AAAAAXNSR0IDN8dNUwAAAAd0SU1FB+gCHQ8MHrOW2j8AAAAtdEVYdENyZWF0aW9uIFRpbWUAVGh1LCAyOSBGZWIgMjAyNCAwNzowODowOSArMDkwMFJpFeUAAAAGUExURQABAgMEBSRO1yYAAAALSURBVHicY2BgBAAABAACv3o/SgAAAABJRU5ErkJggg==",
        // Significant bits on gray, RGB, palette, gray-alpha and RGBA.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAAAAADRSSBWAAAAAXNCSVQI5gpbmQAAAAtJREFUeJxjYGAAAAADAAG4rTpjAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABEAAAAACB2fwVAAAAAXNCSVQQ9WbDzwAAAAtJREFUeJxjYAACAAAFAAF6Xqs/AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAA3NCSVQIBwa7wX4oAAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABEAIAAAAr0DSeAAAAA3NCSVQQDw5v9o7aAAAAC0lEQVR4nGNgQAIAAA0AATBGj/4AAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAAA3NCSVQIBwa7wX4oAAAABlBMVEUAAQIDBAUkTtcmAAAAC0lEQVR4nGNgYAQAAAQAAr96P0oAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAQAAABeK7cBAAAAAnNCSVQIB8VTW5UAAAALSURBVHicY2AAAgAABQABel6rPwAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABEAQAAAAOu2tCAAAAAnNCSVQQD0mTS/4AAAALSURBVHicY2CAAgAACQAB+1K4qQAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAABHNCSVQIBwYFl2ZyhgAAAAtJREFUeJxjYIACAAAJAAH7UripAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABEAYAAACksqPJAAAABHNCSVQQDw4NytpedAAAAAtJREFUeJxjYEADAAARAAHuJgZPAAAAAElFTkSuQmCC",
        // Embedded compressed linear RGB profile, including palette with sBIT.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAA7WlDQ1BMaW7pYWlyZQAAeJxjYGB8kZOcW8xkwMCQm1dSFOTupBARGaXAfoOBmUGGgY9BgkE1Mbm4wDEgwIcBEzBC8LdrYBbDZV2QWVjU4QOcKanFyUD6AxCnJRcUlQCNjACyectLCkDsDCBbpAjoKCC7BsROh7AngNhJEPYSsJqQIGcgeweQLZAOYZ8AsZMg7BsgNtQuEODJycxLTSxSKAb6mUQnEwYlqRUlIDovPy8VRIPCFCLz2QoSamKzEWL50xkYLN4zMDD3I8SSFjMwbO9lYJC4gxBTmcPAwN/MwLBtT3JpURnUKkaQcYT4AOXlQR2mX1b7AAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAA7WlDQ1BMaW7pYWlyZQAAeJxjYGB8kZOcW8xkwMCQm1dSFOTupBARGaXAfoOBmUGGgY9BgkE1Mbm4wDEgwIcBEzBC8LdrYBbDZV2QWVjU4QOcKanFyUD6AxCnJRcUlQCNjACyectLCkDsDCBbpAjoKCC7BsROh7AngNhJEPYSsJqQIGcgeweQLZAOYZ8AsZMg7BsgNtQuEODJycxLTSxSKAb6mUQnEwYlqRUlIDovPy8VRIPCFCLz2QoSamKzEWL50xkYLN4zMDD3I8SSFjMwbO9lYJC4gxBTmcPAwN/MwLBtT3JpURnUKkaQcYT4AOXlQR2mX1b7AAAAA3NCSVQFBgfdBeysAAAABlBMVEUAAQIDBAUkTtcmAAAAC0lEQVR4nGNgYAQAAAQAAr96P0oAAAAASUVORK5CYII=",
        // Suggested palettes with 8- and 16-bit samples and an invalid depth.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAFnNQTFRQYWxldHRl6QAIA2NN/7sSBQsNAAARHoRrfQAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAGnNQTFRXaWRlABAACwEAAcX/////ADUADRDhgAAAAvauvQwAAAALSURBVHicY2AAAwAABwABsoas9AAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABlBMVEUAAQIDBAUkTtcmAAAAFnNQTFRQYWxldHRl6QAIA2NN/7sSBQsNAAARHoRrfQAAABpzUExUV2lkZQAQAAsBAAHF/////wA1AA0Q4YAAAAL2rr0MAAAAC0lEQVR4nGNgYAQAAAQAAr96P0oAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAD3NQTFRCYWQABAAAAAAAAAAAAABMtCw3AAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAAASUVORK5CYII=",
        // Palette histograms with unsigned frequencies.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABAQMAAADO7O3JAAAABlBMVEUAAQIDBAUkTtcmAAAABGhJU1T//wAB56xFFQAAAApJREFUeJxjYAAAAAIAAUivpHEAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABAgMAAACJTJcZAAAADFBMVEUAAQIDBAUGBwgJCgvcTDicAAAACGhJU1T//wABAACAADeNK+8AAAAKSURBVHicY2AAAAACAAFIr6RxAAAAAElFTkSuQmCC",
        // Repeated private chunks before IDAT and a third one after IDAT.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAA3ZwQWcA/wPQuSUlAAAAAHZwQWcBVcKzAAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAACdnBDZ4AAatEdjQAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABlBMVEUAAQIDBAUkTtcmAAAAA3ZwQWcA/wPQuSUlAAAAAHZwQWcBVcKzAAAAC0lEQVR4nGNgYAAAAAMAAbitOmMAAAACdnBDZ4AAatEdjQAAAABJRU5ErkJggg==",
        // Also expose a chunk marked unsafe to copy in the native tree.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAA3ZwQWcA/wPQuSUlAAAAAHZwQWcBVcKzAAAAAXZwQkcTkxeDXAAAAAtJREFUeJxjYAADAAAHAAGyhqz0AAAAAnZwQ2eAAGrRHY0AAAAASUVORK5CYII=",
        // Gray, gray with alpha, and 16-bit RGBA backgrounds.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABBAAAAAAUuc1XAAAAAmJLR0QACdNRm5YAAAAKSURBVHicY2AAAAACAAFIr6RxAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAQAAABeK7cBAAAAAmJLR0QAj9eKvYMAAAALSURBVHicY2AAAgAABQABel6rPwAAAABJRU5ErkJggg==",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABEAYAAACksqPJAAAABmJLR0QBAQgB//91LxFNAAAAC0lEQVR4nGNgQAMAABEAAe4mBk8AAAAASUVORK5CYII=",
        // RGB and palette background, including transparency reordering.
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAABmJLR0QACwAWACHaUUXyAAAAC0lEQVR4nGNgAAMAAAcAAbKGrPQAAAAASUVORK5CYII=",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABlBMVEUAAQIDBAUkTtcmAAAAAWJLR0QB/wIt3gAAAAtJREFUeJxjYGAEAAAEAAK/ej9KAAAAAElFTkSuQmCC",
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAMAAADD/I+4AAAABlBMVEUAAQIDBAUkTtcmAAAAAnRSTlP/AOW3MEoAAAABYktHRAH/Ai3eAAAAC0lEQVR4nGNgYAQAAAQAAr96P0oAAAAASUVORK5CYII=",
    };

    static boolean limitReference;
    static final int PRIVATE_RGB = DATA.length - 9;
    static final int PRIVATE_INDEXED = DATA.length - 8;
    static final int PRIVATE_UNSAFE = DATA.length - 7;

    static void checkPrivateChunks(byte[] png, boolean edited) {
        boolean data = false;
        int before = 0, after = 0;
        for (int pos = 8; pos <= png.length - 12;) {
            int size = 0;
            for (int i = 0; i < 4; i++) size = (size << 8) | (png[pos + i] & 255);
            if (size < 0 || size > png.length - pos - 12) throw new AssertionError("chunk size");
            String key = new String(png, pos + 4, 4, java.nio.charset.StandardCharsets.US_ASCII);
            if (key.equals("IDAT")) data = true;
            if (key.equals("vpAg")) {
                if (data || size != (before == 0 ? 3 : 0)) throw new AssertionError("vpAg order");
                if (before++ == 0 && png[pos + 8] != (edited ? 1 : 0)) throw new AssertionError("vpAg data");
            }
            if (key.equals("vpCg")) {
                if (!data || size != 2 || (png[pos + 8] & 255) != (edited ? 129 : 128))
                    throw new AssertionError("vpCg order or data");
                after++;
            }
            pos += 12 + size;
        }
        if (before != 2 || after != (System.getProperty("java.specification.version").equals("1.8") ? 0 : 1))
            throw new AssertionError("missing private chunks");
    }

    static void checkChunkOrder(byte[] png) {
        boolean palette = false;
        for (int start = 8; start <= png.length - 12;) {
            int length = 0;
            for (int i = 0; i < 4; i++) length = (length << 8) | (png[start + i] & 255);
            if (length < 0 || length > png.length - start - 12) throw new AssertionError("chunk length");
            String type = new String(png, start + 4, 4, java.nio.charset.StandardCharsets.US_ASCII);
            if (type.equals("PLTE")) palette = true;
            if (type.equals("IDAT")) return;
            if (palette && (type.equals("sBIT") || type.equals("gAMA") || type.equals("sRGB")
                    || type.equals("cHRM") || type.equals("iCCP"))) throw new AssertionError(type + " after PLTE");
            start += 12 + length;
        }
        throw new AssertionError("missing IDAT");
    }
    static void tree(Node n) {
        String name = n.getNodeName();
        if (name.startsWith("UnknownChunk") || name.startsWith("hIST") || name.startsWith("sPLT") || name.equals("iCCP") || name.startsWith("sBIT") || name.equals("SignificantBitsPerSample")
                || name.startsWith("bKGD") || name.startsWith("Background") || (name.equals("PLTEEntry") && Integer.parseInt(n.getAttributes().getNamedItem("index").getNodeValue()) < 2)
                || name.equals("cHRM") || name.equals("gAMA") || name.equals("Gamma") || name.equals("sRGB")
                || name.equals("tIME") || name.equals("Document") || name.equals("ImageCreationTime")
                || name.equals("ImageModificationTime") || name.equals("Text") || name.endsWith("Entry") && (name.startsWith("Text") || name.contains("TXt") || name.startsWith("tEXt"))) {
            System.out.print(" " + name);
            if (name.equals("iCCP") || name.equals("UnknownChunk")) {
                byte[] payload = (byte[])((IIOMetadataNode)n).getUserObject();
                System.out.print(" " + payload.length + "/" + java.util.Arrays.hashCode(payload));
                // iCCP returns a detached copy. UnknownChunk exposes the live array.
                if (payload.length != 0) payload[0] ^= 1;
            }
            NamedNodeMap attrs = n.getAttributes();
            for (int j = 0; j < attrs.getLength(); j++) {
                Node attr = attrs.item(j);
                String v = attr.getNodeValue();
                System.out.print(" " + attr.getNodeName() + "=");
                // Only the reference JVM receives this option. The fixture
                // uses one-byte ASCII samples for the two compressed limits.
                if (limitReference && v.length() > 262144) v = v.substring(0, 262144);
                if (v.length() < 80) System.out.print(v);
                else System.out.print(v.length() + "/" + v.hashCode());
            }
        }
        for (Node child = n.getFirstChild(); child != null; child = child.getNextSibling()) tree(child);
    }

    static IIOMetadata metadata(ImageReader r, byte[] bytes, boolean ignore) throws Exception {
        try (ImageInputStream in = ImageIO.createImageInputStream(new ByteArrayInputStream(bytes))) {
            r.setInput(in, false, ignore);
            return r.getImageMetadata(0);
        } finally { r.reset(); }
    }

    public static void main(String[] args) throws Exception {
        limitReference = args.length != 0 && args[0].equals("limit-reference");
        ImageIO.setUseCache(false);
        ImageReader reader = ImageIO.getImageReadersByFormatName("png").next();
        ImageWriter writer = ImageIO.getImageWritersByFormatName("png").next();
        boolean order = args.length > 0 && args[0].equals("chunk-order");
        boolean background = args.length > 0 && args[0].equals("background");
        for (int j = 0; j < DATA.length; j++) {
            if (order && j != PRIVATE_RGB && j != PRIVATE_INDEXED) continue;
            if (background ? j < DATA.length - 8 : j == DATA.length - 1) continue;
            byte[] bytes = java.util.Base64.getDecoder().decode(DATA[j]);
            for (boolean second : new boolean[]{false, true}) {
                boolean ignore = !order && second;
                boolean edited = order && second;
                System.out.print(j + "/" + ignore);
                IIOMetadata meta;
                try {
                    meta = metadata(reader, bytes, ignore);
                } catch (IIOException e) {
                    System.out.println(" IIOException");
                    continue;
                }
                if (!order || edited) {
                    for (String name : meta.getMetadataFormatNames()) tree(meta.getAsTree(name));
                }
                System.out.println();
                if (ignore || j == 4 || j == PRIVATE_UNSAFE) continue;
                BufferedImage image = ImageIO.read(new ByteArrayInputStream(bytes));
                ByteArrayOutputStream out = new ByteArrayOutputStream();
                try (ImageOutputStream stream = ImageIO.createImageOutputStream(out)) {
                    writer.setOutput(stream);
                    writer.write(null, new IIOImage(image, null, meta), null);
                }
                byte[] saved = out.toByteArray();
                checkChunkOrder(saved);
                if (order) {
                    checkPrivateChunks(saved, edited);
                    continue;
                }
                IIOMetadata copy = metadata(reader, saved, false);
                System.out.print("saved");
                tree(copy.getAsTree("javax_imageio_png_1.0"));
                if (j > 4) tree(copy.getAsTree("javax_imageio_1.0"));
                System.out.println();
                meta.reset();
                System.out.print("reset");
                tree(meta.getAsTree("javax_imageio_png_1.0"));
                if (j > 4) tree(meta.getAsTree("javax_imageio_1.0"));
                System.out.println();
            }
        }
        reader.dispose();
        writer.dispose();
    }
}
