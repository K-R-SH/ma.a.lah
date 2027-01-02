import com.tyndalehouse.step.core.service.impl.StrongAugmentationServiceImpl;
import com.tyndalehouse.step.core.service.jsword.JSwordVersificationService;
import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.crosswire.jsword.book.Books;
import org.crosswire.jsword.book.sword.SwordBookMetaData;
import org.crosswire.jsword.book.sword.SwordBookPath;
import org.crosswire.jsword.book.sword.ZVerseBackendDStrong;
import org.crosswire.jsword.passage.Verse;
import org.crosswire.jsword.passage.VerseFactory;
import org.crosswire.jsword.versification.Testament;
import org.crosswire.jsword.versification.Versification;
import org.crosswire.jsword.versification.system.Versifications;

/**
 * Records the letters STEP's JSword adds to the Strong's numbers of a verse:
 * {@code java AugmentDump <module-root> <augmented_strongs.txt> <work-dir> <out.tsv> <every>}.
 * The text of each verse is made up: every number STEP's table names for the verse, three times.
 * One line per verse: numbering, verse, module, the numbers given, the numbers STEP made of them.
 * {@code <module-root>} needs a Bible with Strong's numbers named ASV and one named LXX_th.
 */
public class AugmentDump {
    private static final Pattern LEMMA = Pattern.compile("lemma=\"([^\"]*)\"");
    private static final Pattern REFERENCE =
            Pattern.compile("(\\w+\\.\\d+\\.\\d+)(?:\\((\\d+\\.\\d+)\\))?-?[A-Ia-i]*");

    public static void main(String[] args) throws Exception {
        SwordBookPath.setAugmentPath(new File[] {new File(args[0])});
        String resource = "/com/tyndalehouse/step/core/data/create/augmentedStrongs/augmented_strongs.txt";
        StrongAugmentationServiceImpl service =
                new StrongAugmentationServiceImpl(new JSwordVersificationService());
        String install = args[2] + "/install";
        service.readAndLoad(resource, install);
        service.loadFromSerialization(install);

        Map<String, TreeSet<String>> old = new HashMap<>();
        Map<String, TreeSet<String>> lxx = new HashMap<>();
        Map<String, TreeSet<String>> nt = new HashMap<>();
        read(args[1], old, lxx, nt);
        int every = Integer.parseInt(args[4]);
        try (PrintStream out = new PrintStream(args[3], "UTF-8")) {
            for (String name : new String[] {"KJV", "NRSV", "MT"}) {
                Versification v11n = Versifications.instance().getVersification(name);
                record(out, v11n, "ASV", Testament.OLD, old, every);
                if (!name.equals("MT")) {
                    record(out, v11n, "ASV", Testament.NEW, nt, every);
                }
                if (name.equals("KJV")) {
                    record(out, v11n, "LXX_th", Testament.OLD, lxx, every);
                }
            }
        }
    }

    private static void read(String file, Map<String, TreeSet<String>> old,
            Map<String, TreeSet<String>> lxx, Map<String, TreeSet<String>> nt) throws Exception {
        try (BufferedReader in = new BufferedReader(new InputStreamReader(
                new java.io.FileInputStream(file), StandardCharsets.UTF_8))) {
            String line;
            String number = null;
            while ((line = in.readLine()) != null) {
                if (line.startsWith("@AugmentedStrong=")) {
                    String name = line.substring(line.indexOf('\t') + 1).trim();
                    number = name.substring(0, name.length() - 1);
                    continue;
                }
                boolean septuagint = line.startsWith("@LXXRefs=");
                if (!septuagint && !line.startsWith("@References=")) {
                    continue;
                }
                Map<String, TreeSet<String>> into =
                        number.startsWith("H") ? old : septuagint ? lxx : nt;
                Matcher m = REFERENCE.matcher(line);
                while (m.find()) {
                    String verse = m.group(1);
                    into.computeIfAbsent(verse, k -> new TreeSet<>()).add(number);
                    if (m.group(2) != null) {
                        String book = verse.substring(0, verse.indexOf('.') + 1);
                        into.computeIfAbsent(book + m.group(2), k -> new TreeSet<>()).add(number);
                    }
                }
            }
        }
    }

    private static void record(PrintStream out, Versification v11n, String module,
            Testament testament, Map<String, TreeSet<String>> numbers, int every) throws Exception {
        SwordBookMetaData bmd = (SwordBookMetaData) Books.installed().getBook(module).getBookMetaData();
        int count = 0;
        for (String osis : new TreeSet<>(numbers.keySet())) {
            Verse verse;
            try {
                verse = VerseFactory.fromString(v11n, osis);
            } catch (Exception e) {
                continue;
            }
            if (!verse.getOsisID().equals(osis)
                    || v11n.getTestament(verse.getOrdinal()) != testament
                    || count++ % every != 0) {
                continue;
            }
            List<String> given = new ArrayList<>();
            for (int time = 0; time < 3; time++) {
                given.addAll(numbers.get(osis));
            }
            StringBuilder xml = new StringBuilder();
            for (String n : given) {
                xml.append("<w lemma=\"strong:").append(n).append("\">x</w> ");
            }
            String made = ZVerseBackendDStrong.augmentDStrong(xml.toString(),
                    v11n.getTestamentOrdinal(verse.getOrdinal()), testament, v11n, bmd, verse, null);
            List<String> got = new ArrayList<>();
            Matcher m = LEMMA.matcher(made);
            while (m.find()) {
                got.add(m.group(1).replace("strong:", "").replace(' ', '+'));
            }
            out.println(v11n.getName() + "\t" + osis + "\t" + module + "\t"
                    + String.join(" ", given) + "\t" + String.join(" ", got));
        }
    }
}
