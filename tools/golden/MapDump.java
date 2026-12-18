import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import org.crosswire.jsword.passage.*;
import org.crosswire.jsword.versification.*;
import org.crosswire.jsword.versification.system.*;

/**
 * Map every verse of every registered versification system into every other with JSword's
 * VersificationsMapper, and write per pair: the number of verses, how many map to themselves, how many
 * to nothing, a roll-up hash over all results, and the list of verses whose result is not themselves.
 *
 * JSword has a quirk: a book introduction ("1Cor.0.0") passes the validity check in a system that lacks the
 * book, so mapping it gives a "verse" of that missing book (its OSIS reference is just "1Cor") held as ordinal 0.
 * Those verses are dropped from the result here and counted as "phantom"; jsword-rs returns nothing for them,
 * as the spec asks when no mapping exists.
 * Usage: MapDump out.jsonl [source-name ...]
 */
public class MapDump {
    static String esc(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (char c : s.toCharArray()) {
            switch (c) {
                case '"': b.append("\\\""); break;
                case '\\': b.append("\\\\"); break;
                default: if (c < 0x20) b.append(String.format("\\u%04x", (int) c)); else b.append(c);
            }
        }
        return b.append('"').toString();
    }
    static String hex(byte[] d) {
        StringBuilder b = new StringBuilder();
        for (byte x : d) b.append(String.format("%02x", x));
        return b.toString();
    }
    /**
     * JSword prints the book, chapter and verse a verse was made with. A table entry can name a verse past the end of
     * its chapter ("Mark.10.53" in Segond, which has 52): its ordinal is the next chapter's verse 0. Print by ordinal.
     */
    static String byOrdinal(Versification v, String token) {
        StringBuilder out = new StringBuilder();
        for (String part : token.split("-", -1)) {
            String[] f = part.split("\\.");
            String shown = part;
            if (f.length == 3) {
                BibleBook b = BibleBook.fromExactOSIS(f[0]);
                int c = Integer.parseInt(f[1]), vs = Integer.parseInt(f[2]);
                if (b != null && (c > v.getLastChapter(b) || vs > v.getLastVerse(b, c))) {
                    shown = v.decodeOrdinal(new Verse(v, b, c, vs).getOrdinal()).getOsisID();
                }
            }
            if (out.length() > 0 || token.startsWith("-")) out.append("-");
            out.append(shown);
        }
        return out.toString();
    }

    public static void main(String[] a) throws Exception {
        List<String> names = new ArrayList<String>();
        for (Iterator<String> it = Versifications.instance().iterator(); it.hasNext();) names.add(it.next());
        Collections.sort(names);
        List<String> sources = a.length > 1 ? Arrays.asList(Arrays.copyOfRange(a, 1, a.length)) : names;
        PrintWriter out = new PrintWriter(new File(a[0]), "UTF-8");
        VersificationsMapper mapper = VersificationsMapper.instance();
        for (String sn : sources) {
            Versification src = Versifications.instance().getVersification(sn);
            for (String tn : names) {
                if (tn.equals(sn)) continue;
                Versification tgt = Versifications.instance().getVersification(tn);
                MessageDigest roll = MessageDigest.getInstance("SHA-256");
                int n = 0, same = 0, empty = 0, errors = 0, phantom = 0;
                Set<String> tgtBooks = new HashSet<String>();
                for (Iterator<BibleBook> it = tgt.getBookIterator(); it.hasNext();) tgtBooks.add(it.next().getOSIS());
                StringBuilder changed = new StringBuilder();
                for (int o = 0; o <= src.maximumOrdinal(); o++) {
                    Verse v = src.decodeOrdinal(o);
                    BibleBook b = v.getBook();
                    if (b == BibleBook.INTRO_BIBLE || b == BibleBook.INTRO_OT || b == BibleBook.INTRO_NT) continue;
                    String mine = v.getOsisRef(), res;
                    try {
                        VerseKey k = mapper.mapVerse(v, tgt);
                        res = k == null ? "null" : k.getOsisRef();
                        if (k != null) {
                            // The phantom shows only in the OSIS reference: iterating the key decodes ordinal 0.
                            StringBuilder real = new StringBuilder();
                            for (String token : res.split(",")) {
                                boolean ghost = false;
                                for (String part : token.split("-")) {
                                    if (!part.isEmpty() && !tgtBooks.contains(part.split("\\.")[0])) ghost = true;
                                }
                                if (ghost) { phantom++; continue; }
                                if (real.length() > 0) real.append(",");
                                real.append(byOrdinal(tgt, token));
                            }
                            res = real.toString();
                        }
                    } catch (Throwable t) { res = "ERR:" + t.getClass().getSimpleName(); errors++; }
                    n++;
                    if (res.isEmpty()) empty++;
                    if (res.equals(mine)) same++;
                    else {
                        if (changed.length() > 0) changed.append(",");
                        changed.append("[").append(esc(mine)).append(",").append(esc(res)).append("]");
                    }
                    roll.update((mine + "\t" + res + "\n").getBytes(StandardCharsets.UTF_8));
                }
                out.println("{\"src\":" + esc(sn) + ",\"tgt\":" + esc(tn) + ",\"verses\":" + n + ",\"same\":" + same + ",\"empty\":" + empty
                    + ",\"errors\":" + errors + ",\"phantom\":" + phantom + ",\"rollup_sha256\":\"" + hex(roll.digest()) + "\",\"changed\":[" + changed + "]}");
            }
            System.err.println("done " + sn);
        }
        out.close();
    }
}
