import java.io.*;
import javax.swing.text.html.parser.*;

public class SwingDtdRead implements DTDConstants {
    public static void main(String[] args) throws Exception {
        ByteArrayOutputStream buf = new ByteArrayOutputStream();
        DataOutputStream out = new DataOutputStream(buf);
        out.writeInt(DTD.FILE_VERSION);
        String[] names = {"group", "unit", "label", "mode", "X", "Y"};
        out.writeShort(names.length);
        for (String s : names) out.writeUTF(s);
        out.writeShort(1);
        out.writeShort(2);
        out.writeByte(CDATA);
        out.writeUTF("Hi");
        out.writeShort(1);
        out.writeShort(0);
        out.writeByte(MODEL);
        out.writeByte(2);
        out.write(new byte[]{1, '+', 2, 0, 0, 1, 0, 0});
        out.writeShort(0);
        out.writeShort(1);
        out.writeShort(1);
        out.writeByte(1);
        out.writeShort(3);
        out.writeByte(NAME);
        out.writeByte(FIXED);
        out.writeShort(4);
        out.writeShort(2);
        out.writeShort(4);
        out.writeShort(5);
        DTD d = DTD.getDTD("binary");
        DataInputStream in = new DataInputStream(new ByteArrayInputStream(buf.toByteArray()));
        d.read(in);
        Element g = d.getElement("group");
        System.out.println(in.available() + "/" + d.getEntity("label").getString() + "/" + g.omitEnd()
            + "/" + g.getContent() + "/" + g.inclusions.get(d.getElement("unit").index)
            + "/" + g.getAttributeByValue("Y").getValue());
    }
}
