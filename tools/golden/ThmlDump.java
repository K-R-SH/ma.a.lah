import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import org.crosswire.jsword.book.*;
import org.crosswire.jsword.book.sword.SwordBookMetaData;
import org.crosswire.jsword.book.sword.SwordBookPath;
import org.crosswire.jsword.passage.Key;
import org.jdom2.Content;
import org.jdom2.Element;
import org.jdom2.Text;
import org.jdom2.input.SAXBuilder;

/**
 * ThML commentaries: for every entry, the osisRef of each reference JSword's ThML filter makes, in
 * order, and the text of the entry. An entry JSword cannot read as XML, even with its entities
 * cleaned, is marked: the filter removes tags to recover it, so its references may be gone.
 *
 * java -cp ... ThmlDump <module root> <out dir>
 */
public class ThmlDump {
    static String esc(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (char c : s.toCharArray()) {
            if (c == '"' || c == '\\') b.append('\\').append(c);
            else if (c < 0x20) b.append(String.format("\\u%04x", (int) c));
            else b.append(c);
        }
        return b.append('"').toString();
    }
    static void walk(Content c, List<String> refs, StringBuilder text) {
        if (c instanceof Text) {
            text.append(((Text) c).getText());
        } else if (c instanceof Element) {
            Element e = (Element) c;
            if (e.getName().equals("reference")) refs.add(String.valueOf(e.getAttributeValue("osisRef")));
            for (Content k : e.getContent()) walk(k, refs, text);
        }
    }

    public static void main(String[] a) throws Exception {
        File root = new File(a[0]), out = new File(a[1]);
        out.mkdirs();
        SwordBookPath.setDownloadDir(root);
        for (Book bk : Books.installed().getBooks()) {
            if (bk.getBookCategory() != BookCategory.COMMENTARY) continue;
            if (!"ThML".equalsIgnoreCase(String.valueOf(bk.getBookMetaData().getProperty("SourceType")))) continue;
            PrintWriter w = new PrintWriter(new File(out, bk.getInitials() + ".thml.jsonl"), "UTF-8");
            int n = 0, broken = 0;
            for (Key k : bk.getGlobalKeyList()) {
                String raw;
                try { raw = bk.getRawText(k); } catch (Throwable t) { continue; }
                if (raw == null || raw.isEmpty()) continue;
                boolean strict = true;
                try {
                    new SAXBuilder().build(new StringReader("<xxx>" + raw + "</xxx>"));
                } catch (Exception e) { strict = false; broken++; }
                List<String> refs = new ArrayList<String>();
                StringBuilder text = new StringBuilder();
                for (Content c : ((SwordBookMetaData) bk.getBookMetaData()).getFilter().toOSIS(bk, k, raw)) walk(c, refs, text);
                w.println("{\"ref\":" + esc(k.getOsisID()) + ",\"strict\":" + strict + ",\"refs\":" + esc(String.join("|", refs))
                    + ",\"text\":" + esc(text.toString()) + "}");
                n++;
            }
            w.close();
            System.err.println(bk.getInitials() + ": entries=" + n + " not XML=" + broken);
        }
    }
}
