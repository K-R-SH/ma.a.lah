import "./styles/app.css";
import { QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { HashRouter } from "react-router-dom";
import { App } from "./App";
import { applyCachedTheme } from "./hooks/theme";
import { defaultApi } from "./ipc";
import { ApiProvider } from "./ipc/context";
import { createQueryClient } from "./lib/queryClient";

applyCachedTheme();

const queryClient = createQueryClient({ refetchOnWindowFocus: false });

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root");
createRoot(root).render(
  <StrictMode>
    <ApiProvider api={defaultApi()}>
      <QueryClientProvider client={queryClient}>
        <HashRouter>
          <App />
        </HashRouter>
      </QueryClientProvider>
    </ApiProvider>
  </StrictMode>,
);
