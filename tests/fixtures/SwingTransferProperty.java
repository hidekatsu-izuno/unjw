import java.awt.datatransfer.*;
import javax.swing.*;

public class SwingTransferProperty {
    public static class Bean extends JComponent {
        private String title;
        public String getTitle() { return title; }
        public void setTitle(String title) { this.title = title; }
        public String getReadOnly() { return title; }
    }
    public static void main(String[] args) throws Exception {
        Bean a = new Bean();
        Bean b = new Bean();
        a.setTitle("before");
        TransferHandler handler = new TransferHandler("title");
        System.out.println(handler.getSourceActions(a) + "/"
            + new TransferHandler("missing").getSourceActions(a) + "/"
            + new TransferHandler("readOnly").getSourceActions(a));
        Clipboard cb = new Clipboard("properties");
        handler.exportToClipboard(a, cb, TransferHandler.COPY);
        Transferable t = cb.getContents(null);
        a.setTitle("after");
        DataFlavor flavor = t.getTransferDataFlavors()[0];
        System.out.println(flavor.getPrimaryType() + "/" + flavor.getSubType() + "/"
            + (flavor.getRepresentationClass() == String.class));
        System.out.println(t.isDataFlavorSupported(flavor) + "/" + t.getTransferData(flavor));
        try {
            t.getTransferData(DataFlavor.stringFlavor);
        } catch (UnsupportedFlavorException ex) {
            System.out.println("rejected");
        }
        TransferHandler.TransferSupport support = new TransferHandler.TransferSupport(b, t);
        System.out.println(handler.canImport(support) + "/" + handler.importData(support)
            + "/" + b.getTitle());
        System.out.println(new TransferHandler("readOnly").canImport(support) + "/"
            + handler.canImport(b, new StringSelection("text").getTransferDataFlavors()));
    }
}
