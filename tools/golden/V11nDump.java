import java.io.*;
import java.util.*;
import org.crosswire.jsword.versification.*;
import org.crosswire.jsword.versification.system.*;

/**
 * Dump every registered versification system as JSON: its books in order, and the last verse of each chapter.
 * Output feeds crates/jsword-rs/data/versifications.json. Usage: V11nDump out.json
 */
public class V11nDump {
    public static void main(String[] a) throws Exception {
        List<String> names = new ArrayList<String>();
        for (Iterator<String> it = Versifications.instance().iterator(); it.hasNext();) names.add(it.next());
        Collections.sort(names);
        StringBuilder sb = new StringBuilder("{\n \"systems\": [\n");
        boolean firstSys = true;
        for (String n : names) {
            Versification v = Versifications.instance().getVersification(n);
            if (!firstSys) sb.append(",\n");
            firstSys = false;
            sb.append("  {\"name\": \"").append(n).append("\", \"ot\": [");
            StringBuilder nt = new StringBuilder();
            boolean inNT = false, firstOT = true, firstNT = true;
            for (Iterator<BibleBook> it = v.getBookIterator(); it.hasNext();) {
                BibleBook b = it.next();
                if (b == BibleBook.INTRO_BIBLE || b == BibleBook.INTRO_OT) continue;
                if (b == BibleBook.INTRO_NT) { inNT = true; continue; }
                StringBuilder one = new StringBuilder();
                one.append("{\"osis\": \"").append(b.getOSIS()).append("\", \"last\": [");
                int lc = v.getLastChapter(b);
                for (int c = 1; c <= lc; c++) { if (c > 1) one.append(","); one.append(v.getLastVerse(b, c)); }
                one.append("]}");
                if (!inNT) { if (!firstOT) sb.append(", "); firstOT = false; sb.append(one); }
                else { if (!firstNT) nt.append(", "); firstNT = false; nt.append(one); }
            }
            sb.append("], \"nt\": [").append(nt).append("], \"maxOrdinal\": ").append(v.maximumOrdinal())
              .append(", \"otMaxOrdinal\": ").append(v.maximumOTOrdinal()).append("}");
        }
        sb.append("\n ]\n}\n");
        Writer w = new OutputStreamWriter(new FileOutputStream(a[0]), "UTF-8");
        w.write(sb.toString());
        w.close();
    }
}
