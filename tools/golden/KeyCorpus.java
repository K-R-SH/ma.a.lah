import java.io.*;
import java.util.*;
import org.crosswire.jsword.passage.*;
import org.crosswire.jsword.versification.*;
import org.crosswire.jsword.versification.system.Versifications;

/**
 * Parse a corpus of references with Java JSword and print the result as one tab-separated line per input:
 *   <v11n> TAB <reference> TAB <ranges as startOrdinal-endOrdinal,...> or ERROR TAB <getName()> TAB <getOsisRef()>
 * Input lines are "<v11n> TAB <reference>". Usage: KeyCorpus corpus.tsv out.tsv
 * Also writes the BibleBook enum (OSIS ids in ordinal order) when a third argument names a file.
 */
public class KeyCorpus {
    public static void main(String[] a) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(new FileInputStream(a[0]), "UTF-8"));
        PrintWriter w = new PrintWriter(new OutputStreamWriter(new FileOutputStream(a[1]), "UTF-8"));
        for (String line; (line = in.readLine()) != null;) {
            if (line.isEmpty()) continue;
            String[] f = line.split("\t", 2);
            Versification v = Versifications.instance().getVersification(f[0]);
            String ranges, name = "", osis = "";
            try {
                Passage p = PassageKeyFactory.instance().getKey(v, f[1]);
                StringBuilder sb = new StringBuilder();
                for (Iterator<VerseRange> it = p.rangeIterator(RestrictionType.NONE); it.hasNext();) {
                    VerseRange r = it.next();
                    if (sb.length() > 0) sb.append(",");
                    sb.append(v.getOrdinal(r.getStart())).append("-").append(v.getOrdinal(r.getEnd()));
                }
                ranges = sb.toString();
                name = p.getName();
                osis = p.getOsisRef();
            } catch (Throwable t) {
                ranges = "ERROR";
            }
            w.println(f[0] + "\t" + f[1] + "\t" + ranges + "\t" + name.replace("\t", " ") + "\t" + osis);
        }
        w.close();
        if (a.length > 2) {
            PrintWriter b = new PrintWriter(new OutputStreamWriter(new FileOutputStream(a[2]), "UTF-8"));
            for (BibleBook bk : BibleBook.values()) b.println(bk.getOSIS());
            b.close();
        }
    }
}
