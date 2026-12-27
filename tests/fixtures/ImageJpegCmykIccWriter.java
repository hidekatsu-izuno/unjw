// OpenJDK-only generator. No device profiles are bundled with the runtime.
import java.awt.color.*;
import java.io.*;
import java.nio.ByteBuffer;
import java.nio.file.*;

public class ImageJpegCmykIccWriter {
    static byte[] intents(boolean printer, int intent) {
        ByteBuffer p = ByteBuffer.allocate(212 + 4 * 84);
        p.put(ICC_Profile.getInstance(ColorSpace.CS_LINEAR_RGB).getData(), 0, 128);
        p.putInt(0, p.capacity()).putInt(8, 0x04300000).putInt(64, intent);
        p.putInt(12, printer ? 0x70727472 : 0x6d6e7472).putInt(5);
        p.putInt(0x77747074).putInt(192).putInt(20);
        int offset = 212;
        for (int tag : new int[]{0x44324230, 0x42324430, 0x44324231, 0x42324431}) {
            p.putInt(tag).putInt(offset).putInt(84);
            offset += 84;
        }
        p.putInt(0x58595a20).putInt(0).putInt(63190).putInt(65536).putInt(54061);
        for (int i = 0; i < 4; i++) {
            p.putInt(0x6d706574).putInt(0).putInt(0x00030003).putInt(1).putInt(24).putInt(60);
            p.putInt(0x6d617466).putInt(0).putInt(0x00030003);
            for (int j = 0; j < 9; j++) p.putFloat(j % 4 == 0 ? .2f + i * .15f : .04f);
            p.putFloat(.05f).putFloat(.02f).putFloat(.04f);
        }
        return p.array();
    }

    static byte[] floating(boolean reverse) {
        int src = reverse ? 3 : 4, dst = reverse ? 4 : 3;
        int cells = 1 << src;
        ByteBuffer p = ByteBuffer.allocate(52 + 4 * cells * dst);
        int dims = (src << 16) | dst;
        p.putInt(0x6d706574).putInt(0).putInt(dims).putInt(1);
        p.putInt(24).putInt(p.capacity() - 24);
        p.putInt(0x636c7574).putInt(0).putInt(dims);
        p.putInt(reverse ? 0x02020200 : 0x02020202).putLong(0).putInt(0);
        for (int i = 0; i < cells; i++)
            for (int j = 0; j < dst; j++)
                p.putFloat(reverse ? (i + j) / 11f : (i + j + 3) / 30f);
        return p.array();
    }

    // The relative colorimetric and perceptual paths intentionally differ.
    static byte[] matrix(boolean reverse) {
        int src = reverse ? 3 : 4, dst = reverse ? 4 : 3;
        int dims = (src << 16) | dst;
        ByteBuffer p = ByteBuffer.allocate(36 + 4 * (src + 1) * dst);
        p.putInt(0x6d706574).putInt(0).putInt(dims).putInt(1);
        p.putInt(24).putInt(p.capacity() - 24);
        p.putInt(0x6d617466).putInt(0).putInt(dims);
        for (int i = 0; i < dst; i++)
            for (int j = 0; j < src; j++) p.putFloat(i == j ? .35f : .08f);
        for (int i = 0; i < dst; i++) p.putFloat(.03f * (i + 1));
        return p.array();
    }

    static byte[] curved(boolean reverse) {
        byte[] grid = floating(reverse);
        int n = grid.length - 24;
        ByteBuffer p = ByteBuffer.allocate(32 + n + 204);
        p.put(grid, 0, 12).putInt(2);
        if (reverse) {
            p.putInt(32).putInt(n).putInt(32 + n).putInt(204);
            p.put(grid, 24, n);
        } else {
            p.putInt(32).putInt(204).putInt(236).putInt(n);
        }
        p.putInt(0x63767374).putInt(0).putInt(0x00040004);
        for (int i = 0; i < 4; i++) p.putInt(44 + 40 * i).putInt(40);
        for (int i = 0; i < 4; i++) {
            p.putInt(0x63757266).putInt(0).putInt(0x00010000);
            p.putInt(0x70617266).putInt(0).putInt(0);
            p.putFloat(1 + .25f * i).putFloat(1).putFloat(0).putFloat(0);
        }
        if (!reverse) p.put(grid, 24, n);
        return p.array();
    }

    static byte[] floatingProfile(boolean swap, boolean curves) {
        byte[] base = profile(true, true);
        return deviceProfile(base, swap, new int[]{0x44324230, 0x42324430, 0x44324231, 0x42324431},
                new byte[][]{curves ? curved(false) : floating(false),
                curves ? curved(true) : floating(true), matrix(false), matrix(true)});
    }

    static byte[] deviceProfile(byte[] base, boolean swap, int[] tags, byte[][] tables) {
        int start = 212;
        int size = start;
        for (byte[] table : tables) size += table.length;
        ByteBuffer p = ByteBuffer.allocate(size);
        p.put(base, 0, 128).putInt(0, size).putInt(5);
        p.putInt(0x77747074).putInt(192).putInt(20);
        for (int i = 0; i < tables.length; i++) {
            p.putInt(tags[swap ? i ^ 2 : i]).putInt(start).putInt(tables[i].length);
            start += tables[i].length;
        }
        p.put(base, 168, 20);
        for (byte[] table : tables) p.put(table);
        return p.array();
    }

    static byte[] table(boolean wide, boolean reverse) {
        int src = reverse ? 3 : 4, dst = reverse ? 4 : 3;
        int count = wide ? 2 : 256;
        int cells = reverse ? 27 : 81;
        int size = (wide ? 52 : 48) + (7 * count + cells * dst) * (wide ? 2 : 1);
        ByteBuffer p = ByteBuffer.allocate(size);
        p.putInt(wide ? 0x6d667432 : 0x6d667431).putInt(0);
        p.put((byte)src).put((byte)dst).putShort((short)0x300);
        for (int i = 0; i < 9; i++) p.putInt(i % 4 == 0 ? 65536 : 0);
        if (wide) p.putShort((short)count).putShort((short)count);
        for (int pass = 0; pass < 2; pass++) {
            for (int ch = 0; ch < (pass == 0 ? src : dst); ch++) {
                for (int n = 0; n < count; n++) {
                    if (wide) p.putShort((short)(n * 65535));
                    else p.put((byte)n);
                }
            }
            if (pass == 1) break;
            for (int i = 0; i < cells; i++) {
                int a = i / 27, b = i / 9 % 3, c = i / 3 % 3, d = i % 3;
                int level = a * a + 2 * b + c + d;
                int[] values = reverse ? new int[]{16 * level, 64 * b, 73 * c, 65 * d}
                        : wide ? new int[]{32 + 6 * level, 35 + 6 * level, 28 + 5 * level}
                        : new int[]{30 + 15 * level, 128 + 4 * b, 128 - 3 * c};
                for (int value : values) {
                    if (wide) p.putShort((short)(value * 257));
                    else p.put((byte)value);
                }
            }
        }
        return p.array();
    }

    static byte[] stages(boolean wide, boolean reverse) {
        int[] axes = reverse ? new int[]{2, 4, 3} : new int[]{2, 3, 4, 2};
        int out = reverse ? 4 : 3;
        int cells = 1;
        for (int axis : axes) cells *= axis;
        ByteBuffer p = ByteBuffer.allocate(32 + 16 * 10 + 48 + 20 + cells * out * (wide ? 2 : 1));
        p.putInt(reverse ? 0x6d424120 : 0x6d414220).putInt(0);
        p.put((byte)axes.length).put((byte)out).putShort((short)0);
        p.putInt(32).putInt(80).putInt(128).putInt(240).putInt(176);
        for (int i = 0; i < 10; i++) {
            if (i == 3)
                for (int j = 0; j < 12; j++) p.putInt(j < 9 && j % 4 == 0 ? 65536 : 0);
            p.putInt(0x70617261).putInt(0).putInt(0).putInt(i == 9 ? 131072 : 65536);
        }
        for (int axis : axes) p.put((byte)axis);
        p.position(256);
        p.putInt(wide ? 0x02000000 : 0x01000000);
        for (int i = 0; i < cells; i++) {
            for (int j = 0; j < out; j++) {
                int value = reverse ? 8 * i + j * 11 : wide ? 30 + i + j : j == 0 ? 40 + 3 * i : 128 + i % 5;
                if (wide) p.putShort((short)(value * 257));
                else p.put((byte)value);
            }
        }
        return p.array();
    }

    static byte[] profile(boolean wide, boolean multi) {
        byte[] a = multi ? stages(wide, false) : table(wide, false);
        byte[] b = multi ? stages(wide, true) : table(wide, true);
        int pos = (188 + a.length + 3) & ~3;
        ByteBuffer p = ByteBuffer.allocate((pos + b.length + 3) & ~3);
        p.put(ICC_Profile.getInstance(ColorSpace.CS_sRGB).getData(), 0, 128);
        p.putInt(0, p.capacity()).putInt(8, multi ? 0x04300000 : 0x02100000).putInt(12, 0x70727472);
        p.putInt(16, 0x434d594b).putInt(20, wide ? 0x58595a20 : 0x4c616220).putInt(64, 0);
        p.putInt(3).putInt(0x77747074).putInt(168).putInt(20);
        p.putInt(0x41324230).putInt(188).putInt(a.length);
        p.putInt(0x42324130).putInt(pos).putInt(b.length);
        p.putInt(0x58595a20).putInt(0).putInt(63190).putInt(65536).putInt(54061);
        p.put(a);
        p.position(pos);
        p.put(b);
        return p.array();
    }

    static void write(String name, int transform, byte[] profile) throws Exception {
        byte[] jpeg = ImageJpegCmykProbe.fixture(transform);
        try (DataOutputStream out = new DataOutputStream(new FileOutputStream(name))) {
            out.write(jpeg, 0, 18);
            int step = Math.min(60000, profile.length / 2);
            for (int i = 0; i < profile.length; i += step)
                ImageJpegIccWriter.part(out, profile, i, Math.min(step, profile.length - i),
                        i / step + 1, (profile.length + step - 1) / step);
            out.write(jpeg, 18, jpeg.length - 18);
        }
    }

    public static void main(String[] args) throws Exception {
        for (int i = 0; i < 4; i++) {
            Files.write(Paths.get("display" + i + ".icc"), intents(false, i));
            Files.write(Paths.get("printer" + i + ".icc"), intents(true, i));
            byte[] device = floatingProfile(false, false);
            ByteBuffer.wrap(device).putInt(64, i);
            write("float" + i + ".jpg", 0, device);
        }
        // Keep the perceptual pair and independently omit relative tables.
        for (int i = 0; i < 3; i++) {
            byte[] data = floatingProfile(false, false);
            if ((i & 1) == 0) data[132 + 3 * 12 + 3] = '2';
            if ((i & 2) == 0) data[132 + 4 * 12 + 3] = '2';
            write("partial" + i + ".jpg", 0, data);
        }
        // Supply the integer fallback for one direction only. The other
        // direction has only a perceptual floating-point transform.
        for (int i = 0; i < 4; i++) {
            boolean reverse = (i & 1) != 0;
            int integer = (reverse ? 0x42324130 : 0x41324230) + (i >> 1);
            int unused = reverse ? 0x44324232 : 0x42324432;
            byte[] data = deviceProfile(profile(true, true), false,
                    new int[]{0x44324230, 0x42324430, integer, unused},
                    new byte[][]{floating(false), floating(true), stages(true, reverse), matrix(!reverse)});
            write("partial" + (i + 3) + ".jpg", 0, data);
        }
        write("matrix.jpg", 2, floatingProfile(true, false));
        write("curves.jpg", 0, floatingProfile(false, true));
        write("lab.jpg", 0, profile(false, false));
        write("xyz.jpg", 2, profile(true, false));
        write("stages-lab.jpg", 0, profile(false, true));
        write("stages-xyz.jpg", 2, profile(true, true));
        // A non-identity reverse matrix in a v4 lut16Type can be evaluated
        // by the JDK but cannot be reserialized by its JPEG reader.
        byte[] legacy = profile(true, false);
        ByteBuffer b = ByteBuffer.wrap(legacy);
        b.putInt(8, 0x04200000);
        b.putInt(b.getInt(160) + 12, 2 << 16);
        Files.write(Paths.get("legacy.icc"), legacy);
        write("legacy.jpg", 0, legacy);
        for (int i = 0; i < args.length; i += 2) {
            byte[] data = Files.readAllBytes(Paths.get(args[i + 1]));
            Files.write(Paths.get(args[i] + ".icc"), data);
            write(args[i] + ".jpg", 0, data);
        }
    }
}
