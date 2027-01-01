import java.awt.datatransfer.*;
import java.awt.event.ActionEvent;
import javax.swing.*;

public class SwingTransferClipboard {
    static class Handler extends TransferHandler {
        StringSelection value;
        int calls;
        public int getSourceActions(JComponent c) {
            ++calls;
            return COPY_OR_MOVE;
        }
        protected Transferable createTransferable(JComponent c) { return value; }
        protected void exportDone(JComponent c, Transferable t, int action) {
            System.out.println("done/" + calls + "/" + action + "/" + (t != null && t == value));
        }
        public boolean canImport(JComponent comp, DataFlavor[] flavors) {
            System.out.println("can/" + flavors.length);
            return true;
        }
        public boolean importData(JComponent comp, Transferable t) {
            System.out.println("read/" + (t == value));
            return true;
        }
    }
    static class Busy extends Clipboard {
        Busy() { super("unavailable"); }
        public void setContents(Transferable t, ClipboardOwner o) {
            throw new IllegalStateException("busy");
        }
    }
    static void apply(Action action, JComponent c) {
        String name = (String) action.getValue(Action.NAME);
        action.setEnabled(false);
        action.putValue(Action.NAME, "updated");
        System.out.println(name + "/" + action.getValue(Action.NAME) + "/" + action.isEnabled());
        action.actionPerformed(new ActionEvent(c, ActionEvent.ACTION_PERFORMED, "ignored"));
    }
    public static void main(String[] args) {
        JPanel panel = new JPanel();
        Handler handler = new Handler();
        Clipboard clipboard = new Clipboard("local");
        handler.exportToClipboard(panel, clipboard, TransferHandler.COPY_OR_MOVE);
        handler.exportToClipboard(panel, clipboard, TransferHandler.COPY);
        handler.value = new StringSelection("message");
        handler.exportToClipboard(panel, clipboard, TransferHandler.MOVE);
        TransferHandler.TransferSupport support =
            new TransferHandler.TransferSupport(panel, clipboard.getContents(null));
        System.out.println(handler.canImport(support) + "/" + handler.importData(support));
        try {
            handler.exportToClipboard(panel, new Busy(), TransferHandler.COPY);
        } catch (IllegalStateException ex) {
            System.out.println(ex.getMessage());
        }
        handler.exportAsDrag(panel, null, TransferHandler.MOVE);
        panel.setTransferHandler(handler);
        System.out.println(TransferHandler.getCopyAction() == TransferHandler.getCopyAction());
        apply(TransferHandler.getCopyAction(), panel);
        apply(TransferHandler.getPasteAction(), panel);
        apply(TransferHandler.getCutAction(), panel);
    }
}
