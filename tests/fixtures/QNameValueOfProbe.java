import javax.xml.namespace.QName;

// Keep this probe independent of StAX and new QName(...) so the only
// allocation site for the virtual receivers is the static factory.
public class QNameValueOfProbe {
    public static void main(String[] args) {
        for (String text : new String[]{"{http://java.sun.com}", "{urn:x}item", "", "name", "{urn:あ}名"}) {
            QName name = QName.valueOf(text);
            System.out.println("[" + name.getLocalPart() + "][" + name.getNamespaceURI()
                    + "][" + name.getPrefix() + "] " + name.toString());
            System.out.println(name.equals(QName.valueOf(text)) + " " + name.hashCode());
        }
    }
}
