import java.awt.datatransfer.*;
import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.basic.BasicListUI;

public class SwingTransferList {
    static class Receiver extends TransferHandler {
        public boolean importData(TransferSupport support) {
            try {
                System.out.println("paste/" + support.isDrop() + "/"
                    + support.getTransferable().getTransferData(DataFlavor.stringFlavor));
                return true;
            } catch (Exception ex) {
                throw new AssertionError(ex);
            }
        }
    }

    static Transferable copy(JList<?> list) {
        Clipboard clip = new Clipboard("list");
        list.getTransferHandler().exportToClipboard(list, clip, TransferHandler.COPY);
        return clip.getContents(null);
    }

    public static void main(String[] args) throws Exception {
        JList<String> list = new JList<>(new String[]{"a<&>", "skip", null, "<HtMl>x & y", "末尾"});
        TransferHandler handler = list.getTransferHandler();
        System.out.println((handler instanceof UIResource) + "/" + handler.getSourceActions(list)
            + "/" + (copy(list) == null));
        list.setSelectedIndices(new int[]{4, 2, 3, 0});
        Transferable data = copy(list);
        System.out.println(data.getTransferData(DataFlavor.stringFlavor));
        System.out.println(data.getTransferData(new DataFlavor("text/html;class=java.lang.String")));
        Action copyAction = list.getActionMap().get("copy");
        System.out.println(copyAction == TransferHandler.getCopyAction());
        copyAction.actionPerformed(new ActionEvent(list, ActionEvent.ACTION_PERFORMED, "copy"));
        JPanel target = new JPanel();
        target.setTransferHandler(new Receiver());
        TransferHandler.getPasteAction().actionPerformed(
            new ActionEvent(target, ActionEvent.ACTION_PERFORMED, "paste"));
        list.setUI(null);
        System.out.println(list.getTransferHandler() == null);
        list.setUI(new BasicListUI());
        System.out.println(list.getTransferHandler() == handler);
        Receiver app = new Receiver();
        list.setTransferHandler(app);
        list.setUI(new BasicListUI());
        System.out.println(list.getTransferHandler() == app);
        list.setUI(null);
        System.out.println(list.getTransferHandler() == app);
    }
}
