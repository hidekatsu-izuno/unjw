import java.awt.Rectangle;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.URL;
import javax.swing.JEditorPane;
import javax.swing.text.Document;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;

public class SwingEditorPages {
    static class Pane extends JEditorPane {
        int reads;
        String fragment;
        protected InputStream getStream(URL url) throws IOException {
            if (url.getPath().endsWith("/bad")) throw new IOException("test stream");
            return new ByteArrayInputStream(("read " + ++reads).getBytes("UTF-8"));
        }
        public void scrollToReference(String ref) { fragment = ref; }
        public Rectangle modelToView(int pos) { return new Rectangle(0, pos, 1, 1); }
        public void follow(String name) { super.scrollToReference(name); }
    }
    public static void main(String[] args) throws Exception {
        Pane pane = new Pane();
        System.out.println(pane.getPage() == null);
        String path = "https://example.invalid/page";
        pane.setPage(path);
        Document original = pane.getDocument();
        System.out.println(pane.getPage() + "/" + pane.getText());
        pane.setPage(new URL(path + "#part"));
        System.out.println(pane.getPage().getRef() + "/" + pane.fragment + "/" + (original == pane.getDocument()));
        pane.setPage(path + "2");
        System.out.println(pane.getPage().getPath() + "/" + pane.getText());
        try { pane.setPage(path + "/bad"); } catch (IOException e) { System.out.println(e.getMessage()); }
        try { pane.setPage((String)null); } catch (IOException e) { System.out.println(e.getMessage()); }
        try { new JEditorPane((URL)null); } catch (IOException e) { System.out.println(e.getMessage()); }
        try { new JEditorPane((String)null); } catch (IOException e) { System.out.println(e.getMessage()); }
        URL source = new URL(path + "/data");
        pane.setContentType("text/plain; charset=\"UTF-8\"");
        System.out.println(pane.getClientProperty("charset"));
        pane.read(new ByteArrayInputStream("hello".getBytes("UTF-8")), source);
        System.out.println(pane.getText() + "/" + (pane.getPage() == source));
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        HTMLDocument doc = (HTMLDocument) kit.createDefaultDocument();
        pane.read(new ByteArrayInputStream("<p>Hi <a name='part'>there</a></p>".getBytes("UTF-8")), doc);
        pane.setCaretPosition(0);
        pane.follow("part");
        System.out.println((doc == pane.getDocument()) + "/" + pane.getCaretPosition());
    }
}
