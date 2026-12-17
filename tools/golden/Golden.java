import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import org.crosswire.jsword.book.*;
import org.crosswire.jsword.book.sword.*;
import org.crosswire.jsword.passage.*;

/** Dump parsed config and every verse's raw text from JSword, as golden data. */
public class Golden {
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
    public static void main(String[] a) throws Exception {
        File root = new File(a[0]), out = new File(a[1]);
        out.mkdirs();
        SwordBookPath.setDownloadDir(root);
        List<Book> books = new ArrayList<Book>(Books.installed().getBooks());
        Collections.sort(books, new Comparator<Book>() { public int compare(Book x, Book y) { return x.getInitials().compareTo(y.getInitials()); }});
        PrintWriter idx = new PrintWriter(new File(out, "modules.jsonl"), "UTF-8");
        for (Book bk : books) {
            BookMetaData m = bk.getBookMetaData();
            idx.println("{\"id\":" + esc(bk.getInitials()) + ",\"category\":" + esc(String.valueOf(m.getBookCategory()))
                + ",\"lang\":" + esc(m.getLanguage().getCode()) + ",\"driver\":" + esc(String.valueOf(m.getProperty("ModDrv")))
                + ",\"versification\":" + esc(String.valueOf(m.getProperty("Versification")))
                + ",\"source\":" + esc(String.valueOf(m.getProperty("SourceType")))
                + ",\"compress\":" + esc(String.valueOf(m.getProperty("CompressType")))
                + ",\"block\":" + esc(String.valueOf(m.getProperty("BlockType")))
                + ",\"feature\":" + esc(String.valueOf(m.getProperty("Feature"))) + "}");
            PrintWriter w = new PrintWriter(new File(out, bk.getInitials() + ".verses.jsonl"), "UTF-8");
            int n = 0, empty = 0, err = 0;
            try {
            for (Key k : bk.getGlobalKeyList()) {
                String id = (bk.getBookCategory() == BookCategory.DICTIONARY) ? k.getName() : k.getOsisID(), raw, e = null;
                try { raw = bk.getRawText(k); } catch (Throwable t) { raw = ""; e = t.getClass().getSimpleName(); err++; }
                if (raw == null) raw = "";
                if (raw.isEmpty()) empty++;
                n++;
                w.println("{\"ref\":" + esc(id) + ",\"len\":" + raw.getBytes(StandardCharsets.UTF_8).length + ",\"sha256\":\"" + sha(raw) + "\"" + (e != null ? ",\"error\":" + esc(e) : "") + ",\"raw\":" + esc(raw) + "}");
            }
            } catch (Throwable t) { idx.println("{\"id\":" + esc(bk.getInitials()) + ",\"jsword_failure\":" + esc(t.toString()) + "}"); System.err.println(bk.getInitials() + ": JSWORD FAILED " + t); }
            w.close();
            System.err.println(bk.getInitials() + ": keys=" + n + " empty=" + empty + " errors=" + err);
        }
        idx.close();
    }
}
