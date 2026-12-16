import java.io.*;
import java.util.*;
import org.crosswire.jsword.book.*;
import org.crosswire.jsword.book.sword.*;

/** Dump selected parsed configuration values from JSword, one line per module and key. */
public class ConfDump {
    static final String[] KEYS = {"ModDrv","DataPath","SourceType","Versification","Lang","CompressType","BlockType","Encoding","Feature","GlobalOptionFilter","Direction","DistributionLicense","Description","About","Version","LCSH","TextSource","CopyrightHolder"};
    public static void main(String[] a) throws Exception {
        SwordBookPath.setDownloadDir(new File(a[0]));
        List<Book> books = new ArrayList<Book>(Books.installed().getBooks());
        Collections.sort(books, new Comparator<Book>() { public int compare(Book x, Book y) { return x.getInitials().compareTo(y.getInitials()); }});
        PrintWriter w = new PrintWriter(new File(a[1]), "UTF-8");
        for (Book b : books) {
            BookMetaData m = b.getBookMetaData();
            for (String k : KEYS) {
                Object v = m.getProperty(k);
                String s = v == null ? "<none>" : v.toString().replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t");
                w.println(b.getInitials() + "\t" + k + "\t" + s);
            }
        }
        w.close();
    }
}
