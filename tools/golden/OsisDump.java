import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import org.crosswire.jsword.book.*;
import org.crosswire.jsword.book.filter.osis.OSISFilter;
import org.crosswire.jsword.book.sword.*;
import org.crosswire.jsword.passage.*;
import org.jdom2.*;
import org.jdom2.input.SAXBuilder;

/**
 * Dump the structure of JSword's normalised OSIS for every verse of every OSIS Bible module.
 *
 * A verse is the list of content nodes OSISFilter returns. Its signature is the pre-order walk:
 * an element is name[sorted attribute names](children), a text run is T&lt;UTF-16 length&gt;.
 * Comments and processing instructions are left out. Also written: a hash of all text in
 * document order, counts of words with Strong's numbers and morphology, and whether the
 * text parsed as XML without any repair.
 *
 * Dictionary modules (lexicons) are dumped too, into the folder next to the output folder called
 * entrydoc: one line per entry with the text of the entry after the module's own filter (the one
 * JSword reads that module with) and, for the plain-text filter, the structure. OSISFilter keeps
 * only text for TEI markup, so a TEI entry has no structure to compare, only its text.
 */
public class OsisDump {
    static String esc(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (char c : s.toCharArray()) {
            switch (c) {
                case '"': b.append("\\\""); break;
                case '\\': b.append("\\\\"); break;
                case '\n': b.append("\\n"); break;
                case '\r': b.append("\\r"); break;
                case '\t': b.append("\\t"); break;
                default: if (c < 0x20) b.append(String.format("\\u%04x", (int) c)); else b.append(c);
            }
        }
        return b.append('"').toString();
    }
    static String sha(String s) throws Exception {
        byte[] d = MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8));
        StringBuilder b = new StringBuilder();
        for (byte x : d) b.append(String.format("%02x", x));
        return b.toString();
    }
    static StringBuilder text = new StringBuilder();
    static int words, strongs, morphs, elements, texts;

    static boolean empty(Element e, String attr) {
        String v = e.getAttributeValue(attr);
        return v == null || v.trim().isEmpty();
    }

    static void walk(Content c, StringBuilder sig) {
        if (c instanceof Text) {
            String t = ((Text) c).getText();
            sig.append('T').append(t.length());
            text.append(t).append('\u0001');
            texts++;
        } else if (c instanceof Element) {
            Element e = (Element) c;
            elements++;
            TreeSet<String> names = new TreeSet<String>();
            for (Attribute a : e.getAttributes()) {
                // An empty lemma or morph attribute counts as absent on a word: the Rust tree keeps
                // word data as typed lists, and an empty list has no attribute to write back.
                if (e.getName().equals("w") && (a.getName().equals("lemma") || a.getName().equals("morph")) && a.getValue().trim().isEmpty()) continue;
                names.add(a.getQualifiedName());
            }
            if (e.getName().equals("w")) {
                words++;
                String l = e.getAttributeValue("lemma");
                if (l != null && l.contains("strong:")) strongs++;
                if (!empty(e, "morph")) morphs++;
            }
            sig.append(e.getQualifiedName()).append('[').append(String.join(",", names)).append(']');
            if (!e.getContent().isEmpty()) {
                sig.append('(');
                for (Content k : e.getContent()) walk(k, sig);
                sig.append(')');
            }
            sig.append(';');
        }
        // comments and processing instructions are not part of the structure
    }

    static String repair(String plain) {
        return plain.replace("<div>", "<div sID=\"xyz\"/>").replace("</div>", "<div eID=\"xyz\"/>")
            .replace("</chapter>", "<chapter eID=\"xyz\"/>").replace("<speech>", "<speech sID=\"xyz\"/>")
            .replace("</speech>", "<speech eID=\"xyz\"/>");
    }

    public static void main(String[] a) throws Exception {
        File root = new File(a[0]), out = new File(a[1]);
        out.mkdirs();
        SwordBookPath.setDownloadDir(root);
        List<Book> books = new ArrayList<Book>(Books.installed().getBooks());
        Collections.sort(books, new Comparator<Book>() { public int compare(Book x, Book y) { return x.getInitials().compareTo(y.getInitials()); }});
        OSISFilter filter = new OSISFilter();
        for (Book bk : books) {
            if (bk.getBookCategory() != BookCategory.BIBLE) continue;
            if (!"OSIS".equalsIgnoreCase(String.valueOf(bk.getBookMetaData().getProperty("SourceType")))) continue;
            PrintWriter w = new PrintWriter(new File(out, bk.getInitials() + ".osis.jsonl"), "UTF-8");
            int n = 0, repaired = 0;
            for (Key k : bk.getGlobalKeyList()) {
                String raw;
                try { raw = bk.getRawText(k); } catch (Throwable t) { continue; }
                if (raw == null || raw.isEmpty()) continue;
                boolean strict = true;
                try {
                    new SAXBuilder().build(new StringReader("<xxx>" + repair(raw) + "</xxx>"));
                } catch (Exception e) { strict = false; repaired++; }
                text.setLength(0); words = strongs = morphs = elements = texts = 0;
                StringBuilder sig = new StringBuilder();
                for (Content c : filter.toOSIS(bk, k, raw)) walk(c, sig);
                w.println("{\"ref\":" + esc(k.getOsisID()) + ",\"strict\":" + strict + ",\"words\":" + words + ",\"strongs\":" + strongs
                    + ",\"morphs\":" + morphs + ",\"elements\":" + elements + ",\"texts\":" + texts
                    + ",\"text_sha256\":\"" + sha(text.toString()) + "\",\"sig\":" + esc(sig.toString()) + "}");
                n++;
            }
            w.close();
            System.err.println(bk.getInitials() + ": verses=" + n + " repaired=" + repaired);
        }
        File entryOut = new File(out.getAbsoluteFile().getParentFile(), "entrydoc");
        entryOut.mkdirs();
        for (Book bk : books) {
            if (bk.getBookCategory() != BookCategory.DICTIONARY) continue;
            // only the source types the Rust parser reads: TEI markup and plain text
            String st = String.valueOf(bk.getBookMetaData().getProperty("SourceType"));
            if (!st.equalsIgnoreCase("TEI") && !st.equalsIgnoreCase("Plain") && !st.equalsIgnoreCase("Plaintext") && !st.equals("null") && !st.isEmpty()) continue;
            org.crosswire.jsword.book.filter.Filter f = ((SwordBookMetaData) bk.getBookMetaData()).getFilter();
            boolean plain = f instanceof org.crosswire.jsword.book.filter.plaintext.PlainTextFilter;
            PrintWriter w = new PrintWriter(new File(entryOut, bk.getInitials() + ".entrydoc.jsonl"), "UTF-8");
            int n = 0;
            for (Key k : bk.getGlobalKeyList()) {
                String raw;
                try { raw = bk.getRawText(k); } catch (Throwable t) { continue; }
                if (raw == null || raw.isEmpty()) continue;
                text.setLength(0); words = strongs = morphs = elements = texts = 0;
                StringBuilder sig = new StringBuilder();
                for (Content c : f.toOSIS(bk, k, raw)) walk(c, sig);
                // All text as one string: how it is cut into runs differs between the two trees.
                String all = text.toString().replace("\u0001", "");
                // For TEI the filter pads every element with spaces, which the Rust tree does not do,
                // so the text is also given without space, tab and newline.
                String bare = all.replaceAll("[ \\t\\n\\r]", "");
                w.println("{\"key\":" + esc(k.getName()) + ",\"structure\":" + plain + ",\"text_len\":" + all.length()
                    + ",\"text_sha256\":\"" + sha(all) + "\",\"bare_sha256\":\"" + sha(bare) + "\",\"sig\":" + esc(plain ? sig.toString() : "") + "}");
                n++;
            }
            w.close();
            System.err.println(bk.getInitials() + ": entries=" + n + " filter=" + f.getClass().getSimpleName());
        }
    }
}
