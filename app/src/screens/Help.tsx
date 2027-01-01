import { useNavigate } from "react-router-dom";
import { IconButton } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";

const SECTIONS: { id: string; title: string; body: string }[] = [
  {
    id: "reading",
    title: "Reading a chapter",
    body: "The app opens at the last place you read. Use the arrow buttons at the top to turn the page (on a narrow screen, the buttons at the end of the chapter); Alt with the left or right arrow key does the same. The version button next to the passage name shows which version you read; choose it to read the same place in another. Small numbers mark verses, and a boxed letter opens a note in place. The pencil button turns Study marks on and off, and the T button opens the text settings.",
  },
  {
    id: "passage",
    title: "Going to a passage",
    body: "Choose the passage name at the top, for example “John 3”. Type a reference such as “jn 3:16” or “John 3:16-18”, or pick the book, chapter and verse from the lists; the line under the field says how it reads. A verse you go to is marked for a moment.",
  },
  {
    id: "words",
    title: "Studying words and verses",
    body: "With Study marks on, rest the pointer or the keyboard on a marked word to see its meaning at a glance; on a touch screen, tap it once. Click it, press Enter, tap it again or choose More to open the word panel, whose Verses tab lists the verses that have the word. The switch for this Quick lexicon is in Settings. Choose a verse number for Words in this verse, which lists the original words with the number of verses that have each, and Related verses, which shows verses close in meaning or sharing the less common words. Words in this verse and the vocabulary list need a Bible with Strong's numbers.",
  },
  {
    id: "compare",
    title: "Comparing versions",
    body: "On a wide window, choose Parallel at the top to read versions side by side. Add a version with Add version, change one with its name above the text, and drag the line between two versions to give one more room. Verses line up by reference. On a phone the app shows one version at a time.",
  },
  {
    id: "search",
    title: "Searching",
    body: 'Open Search, type and press Enter. Words finds verses that hold every word, in any order. There, "quoted words" must stand together, OR takes either word (faith OR hope), -world leaves a word out and lov* finds any ending. Where the Bible\'s language allows it, the "Other forms of a word" switch makes plain words find loved for love; Phrase finds the words next to each other; Strong\'s number finds a number such as G509 or H430. These three look at the text of the verses and psalm titles, not at footnotes, cross-references or section headings. Accents, Greek breathings and Hebrew points do not matter. With the switch off, words are matched whole: love does not find loved. You can tick several Bibles in "Search in": each verse is listed once, with the text of every Bible that matched. Each Bible has its own index, built in the background. Word finds a Hebrew or Greek word or a name: pick English for a meaning or a name, or Hebrew or Greek and type the word in its own letters, as a Strong\'s number or as it sounds (hesed, agape). Choose it from the list to see its verses; untick forms to leave them out, or follow a related word. Subject lists the topics of Nave\'s Topical Bible, in English, and the section headings of the ticked Bibles that hold every word typed; open a subheading to read its verses.',
  },
  {
    id: "notes",
    title: "Notes and bookmarks",
    body: "In the Reader or Parallel, choose a verse number to bookmark the verse, highlight it or add a note. The Notes screen lists them all: filter by kind, search your own words or a reference such as “Ps 51”, and open one to read or change it. The plus button starts a note on a reference you type. They are kept on this device only; use Export notes to make a backup file and Import notes to read one back.",
  },
  {
    id: "cross-references",
    title: "Cross-references",
    body: "Choose a verse number, then Cross-references, to see other passages about that verse: where the Old Testament is quoted, parallel accounts, and the references of the Treasury of Scripture Knowledge. Choose a reference to read it in a small window that stays open while you go on reading. Drag it by its title, resize it from its corner, minimise it, or open the passage. References inside a Bible’s footnotes open the same way.",
  },
  {
    id: "adding",
    title: "Adding a Bible",
    body: "Open Library, then choose a module .zip file or a folder that holds modules. The files are checked first, and nothing changes if they are not valid. A module you already have is skipped, not replaced.",
  },
  {
    id: "downloading",
    title: "Downloading and updating",
    body: "Under Available to download in Library, press Get the lists to see the Bibles and lexicons that the repositories offer, then Download. This needs the internet, and the app asks first, because a connection shows your address to the repository. Check for updates reads the lists again; a newer version shows an Update button on the installed module. If a download or an update fails, your library stays as it was. You can turn repositories off or add your own. Only add one you trust.",
  },
  {
    id: "settings",
    title: "Settings",
    body: "Choose a light, dark or system theme, the text size, and whether red letters, verse numbers and study marks are shown. Study marks draw a line below each word that has Strong's data.",
  },
  {
    id: "about",
    title: "About and licences",
    body: "The app includes the Berean Standard Bible, the Strong's lexicons and the Treasury of Scripture Knowledge. Each module's licence and credit is shown in the Library. The full guide is on the project website.",
  },
];

function goTo(id: string) {
  const el = document.getElementById(id);
  if (!el) return;
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  el.scrollIntoView({ behavior: reduce ? "auto" : "smooth", block: "start" });
  el.focus({ preventScroll: true });
}

/** Plain text, no network. The contents list moves focus to the section so keyboard users follow. */
export function Help() {
  const navigate = useNavigate();
  return (
    <div className="page">
      <div className="help__head">
        <IconButton
          icon="left"
          label="Back to Settings"
          variant="secondary"
          onClick={() => navigate("/settings")}
        />
        <h1 className="page__title" style={{ marginBottom: 0 }}>
          Help
        </h1>
      </div>
      <div className="help__cols">
        <Card aria-label="Contents" className="help__toc">
          <nav aria-label="Contents">
            <ul>
              {SECTIONS.map((s) => (
                <li key={s.id}>
                  <button type="button" onClick={() => goTo(s.id)}>
                    {s.title}
                  </button>
                </li>
              ))}
            </ul>
          </nav>
        </Card>
        <Card className="help__body">
          {SECTIONS.map((s) => (
            <section key={s.id} aria-labelledby={s.id}>
              <h2 id={s.id} tabIndex={-1}>
                {s.title}
              </h2>
              <p>{s.body}</p>
            </section>
          ))}
        </Card>
      </div>
    </div>
  );
}
