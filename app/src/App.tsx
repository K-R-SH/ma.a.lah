import { Navigate, Route, Routes } from "react-router-dom";
import { Shell } from "@/components/shell/Shell";
import { useSettings } from "@/hooks/queries";
import { useApplySettings } from "@/hooks/theme";
import { Help } from "@/screens/Help";
import { Library } from "@/screens/Library";
import { Reader } from "@/screens/Reader";
import { Settings } from "@/screens/Settings";

export function App() {
  useApplySettings(useSettings().data);
  return (
    <Routes>
      <Route element={<Shell />}>
        <Route path="/read/:module?/:book?/:chapter?" element={<Reader />} />
        <Route path="/library" element={<Library />} />
        <Route path="/settings" element={<Settings />} />
        <Route path="/help" element={<Help />} />
        {/* Search and Notes are not built yet; their addresses go back to Read. */}
        <Route path="*" element={<Navigate to="/read" replace />} />
      </Route>
    </Routes>
  );
}
