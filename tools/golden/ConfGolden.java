import java.io.*;
import java.util.*;
import org.crosswire.jsword.book.*;
import org.crosswire.jsword.book.sword.*;

/**
 * Dump every property JSword holds for each installed module, one JSON line per module:
 * {"id": ..., "props": {key: value}} with keys sorted. List values are joined with a newline (as JSword does).
 * Usage: ConfGolden <module-root> <out.jsonl>
 */
public class ConfGolden {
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
    public static void main(String[] a) throws Exception {
        SwordBookPath.setDownloadDir(new File(a[0]));
        List<Book> books = new ArrayList<Book>(Books.installed().getBooks());
        Collections.sort(books, new Comparator<Book>() { public int compare(Book x, Book y) { return x.getInitials().compareTo(y.getInitials()); }});
        PrintWriter w = new PrintWriter(new File(a[1]), "UTF-8");
        for (Book b : books) {
            Map<String, Object> props = new TreeMap<String, Object>(b.getBookMetaData().getProperties());
            StringBuilder sb = new StringBuilder("{\"id\":" + esc(b.getInitials()) + ",\"props\":{");
            boolean first = true;
            for (Map.Entry<String, Object> e : props.entrySet()) {
                if (e.getValue() == null) continue;
                if (!first) sb.append(",");
                first = false;
                sb.append(esc(e.getKey())).append(":").append(esc(e.getValue().toString()));
            }
            w.println(sb.append("}}"));
        }
        w.close();
    }
}
