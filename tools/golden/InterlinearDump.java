import com.tyndalehouse.step.core.data.EntityDoc;
import com.tyndalehouse.step.core.service.jsword.JSwordVersificationService;
import com.tyndalehouse.step.core.xsl.impl.MultiInterlinearProviderImpl;
import java.io.File;
import java.io.PrintStream;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.List;
import org.crosswire.jsword.book.Book;
import org.crosswire.jsword.book.BookData;
import org.crosswire.jsword.book.Books;
import org.crosswire.jsword.book.sword.SwordBookPath;
import org.crosswire.jsword.passage.Verse;
import org.crosswire.jsword.versification.BibleBook;
import org.crosswire.jsword.versification.Versification;
import org.jdom2.Element;

/**
 * Records what STEP's interlinear matching puts under each tagged word of a chapter:
 * {@code java InterlinearDump <module-root> <out.jsonl>}. One line per case and verse, with the
 * number of tagged words and a SHA-256 of what stands under them (never module text).
 */
public class InterlinearDump {
    /** First version, other version, book, chapter. */
    private static final String[][] CASES = {
        {"Tisch", "ASV", "John", "1"},
        {"ASV", "Tisch", "John", "1"},
        {"OSHB", "ASV", "Ps", "23"},
        {"ASV", "OSHB", "Ps", "23"},
        {"OSHB", "ASV", "Gen", "1"},
        {"ASV", "OSHB", "Gen", "1"},
    };

    public static void main(String[] args) throws Exception {
        SwordBookPath.setAugmentPath(new File[] {new File(args[0])});
        JSwordVersificationService service = new JSwordVersificationService();
        try (PrintStream out = new PrintStream(args[1], "UTF-8")) {
            for (String[] c : CASES) {
                record(out, service, c[0], c[1], c[2], Integer.parseInt(c[3]));
            }
        }
    }

    private static void record(PrintStream out, JSwordVersificationService service, String first,
            String other, String bookName, int chapter) throws Exception {
        Book base = service.getBookFromVersion(first);
        if (base == null || service.getBookFromVersion(other) == null) {
            System.err.println("skipped " + first + " " + other + ": module not found");
            return;
        }
        Versification v11n = service.getVersificationForVersion(base);
        BibleBook book = BibleBook.fromOSIS(bookName);
        int last = v11n.getLastVerse(book, chapter);
        MultiInterlinearProviderImpl provider = new MultiInterlinearProviderImpl(first, v11n, other,
                bookName + " " + chapter, service, (key, version, reference) -> new EntityDoc[0],
                false, false, false);
        for (int n = 1; n <= last; n++) {
            Verse verse = new Verse(v11n, book, chapter, n);
            List<Element> words = new ArrayList<>();
            collect(new BookData(base, verse).getOsisFragment(), words);
            StringBuilder under = new StringBuilder();
            for (Element w : words) {
                String text = provider.getWord(other, verse.getOsisID(),
                        w.getAttributeValue("lemma"), w.getAttributeValue("morph"));
                under.append(letters(text.replace("#", "["))).append('|');
            }
            out.println("{\"first\":\"" + first + "\",\"other\":\"" + other + "\",\"book\":\""
                    + bookName + "\",\"chapter\":" + chapter + ",\"verse\":" + n + ",\"words\":"
                    + words.size() + ",\"sha256\":\"" + sha256(under.toString()) + "\"}");
            if (System.getProperty("show") != null) {
                System.err.println(first + ">" + other + " " + verse.getOsisID() + " " + under);
            }
        }
    }

    /** The tagged words that have text, outside notes, in order. */
    private static void collect(Element element, List<Element> out) {
        if (element.getName().equals("note")) {
            return;
        }
        if (element.getName().equals("w")) {
            if (element.getAttributeValue("lemma") != null
                    && element.getAttributeValue("lemma").contains("strong:")
                    && !element.getValue().trim().isEmpty()) {
                out.add(element);
            }
            return;
        }
        for (Element child : element.getChildren()) {
            collect(child, out);
        }
    }

    /** Letters and digits only: the two sides differ in punctuation and spacing by design. */
    private static String letters(String s) {
        StringBuilder out = new StringBuilder();
        s.codePoints().filter(Character::isLetterOrDigit).forEach(out::appendCodePoint);
        return out.toString();
    }

    private static String sha256(String s) throws Exception {
        StringBuilder hex = new StringBuilder();
        for (byte b : MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8))) {
            hex.append(String.format("%02x", b));
        }
        return hex.toString();
    }
}
