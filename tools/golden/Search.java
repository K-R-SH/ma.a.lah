import java.io.*;
import java.util.*;
import org.crosswire.jsword.book.*;
import org.crosswire.jsword.book.sword.*;
import org.crosswire.jsword.index.*;
import org.crosswire.jsword.passage.*;

/** Build JSword's Lucene index for a module and print result sets for queries.
 *  usage: Search <module-root> <module> <query>...   queries as "t:<words>" (all of them), "p:<phrase>" or "s:<G1234 ...>" (all of them) */
public class Search {
    public static void main(String[] a) throws Exception {
        SwordBookPath.setDownloadDir(new File(a[0]));
        Book book = Books.installed().getBook(a[1]);
        IndexManager im = IndexManagerFactory.getIndexManager();
        im.setIndexPolicy(new IndexPolicyAdapter() { public boolean isStrongsIndexed() { return true; } });
        long t0 = System.currentTimeMillis();
        if (!im.isIndexed(book)) {
            im.scheduleIndexCreation(book);
            for (int i = 0; i < 1200 && !im.isIndexed(book); i++) Thread.sleep(500);
        }
        System.err.println(a[1] + ": indexed=" + im.isIndexed(book) + " in " + (System.currentTimeMillis() - t0) + " ms");
        for (int i = 2; i < a.length; i++) {
            String q = a[i], kind = q.substring(0, 2), arg = q.substring(2);
            String req;
            if (kind.equals("r:")) req = arg;
            else if (kind.equals("p:")) req = "\"" + arg + "\"";
            else if (kind.equals("s:")) { StringBuilder b = new StringBuilder(); for (String n : arg.split("\\s+")) b.append("+strong:").append(n.toUpperCase()).append(" "); req = b.toString().trim(); }
            else { StringBuilder b = new StringBuilder(); for (String w : arg.split("\\s+")) b.append("+").append(w).append(" "); req = b.toString().trim(); }
            Key k = book.find(req);
            List<String> refs = new ArrayList<String>();
            for (Key leaf : k) refs.add(leaf.getOsisID());
            Collections.sort(refs);
            System.out.println(kind + "\t" + arg + "\t" + refs.size() + "\t" + String.join(",", refs));
        }
        im.closeAllIndexes();
        System.exit(0);
    }
}
