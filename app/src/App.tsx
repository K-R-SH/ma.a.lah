import { Navigate, Route, Routes } from "react-router-dom";
import { Toaster } from "@/components/ds/Toaster";
import { DraftProvider } from "@/components/notes/draft";
import { PreviewProvider } from "@/components/reader/Previews";
import { NoteProvider } from "@/components/reader/verseStudy";
import { Shell } from "@/components/shell/Shell";
import { useSettings } from "@/hooks/queries";
import { useApplySettings } from "@/hooks/theme";
import { Help } from "@/screens/Help";
import { Library } from "@/screens/Library";
import { Notes } from "@/screens/Notes";
import { Reader } from "@/screens/Reader";
import { Search } from "@/screens/Search";
import { Settings } from "@/screens/Settings";

export function App() {
  useApplySettings(useSettings().data);
  return (
    <>
      <Toaster />
      <PreviewProvider>
        <NoteProvider>
          <DraftProvider>
            <Routes>
              <Route element={<Shell />}>
                <Route path="/read/:module?/:book?/:chapter?" element={<Reader />} />
                <Route path="/search" element={<Search />} />
                <Route path="/library" element={<Library />} />
                <Route path="/settings" element={<Settings />} />
                <Route path="/help" element={<Help />} />
                <Route path="/notes/:id?" element={<Notes />} />
                <Route path="*" element={<Navigate to="/read" replace />} />
              </Route>
            </Routes>
          </DraftProvider>
        </NoteProvider>
      </PreviewProvider>
    </>
  );
}
