import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import type { ReactNode } from "react";
import { MemoryRouter } from "react-router-dom";
import { App } from "@/App";
import type { Api } from "@/ipc/api";
import { ApiProvider } from "@/ipc/context";

/** `beside` goes inside the router, for a test that needs the browser's own controls. */
export function renderApp(api: Api, route = "/read", beside?: ReactNode) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return render(
    <ApiProvider api={api}>
      <QueryClientProvider client={queryClient}>
        <MemoryRouter initialEntries={[route]}>
          <App />
          {beside}
        </MemoryRouter>
      </QueryClientProvider>
    </ApiProvider>,
  );
}

/**
 * Pretend the operating system prefers dark (or not), and let a test change its mind. With
 * `phone`, the window also counts as narrower than 640 px.
 */
export function mockColorScheme(initialDark: boolean, phone = false, narrow = phone) {
  let dark = initialDark;
  const listeners = new Set<() => void>();
  window.matchMedia = ((query: string) => ({
    get matches() {
      // The word study is one column under 960 px; a phone is narrower still.
      if (query.includes("959")) return narrow;
      if (query.includes("max-width")) return phone;
      return query.includes("prefers-color-scheme: dark") ? dark : false;
    },
    media: query,
    addEventListener: (_: string, l: () => void) => listeners.add(l),
    removeEventListener: (_: string, l: () => void) => listeners.delete(l),
  })) as unknown as typeof window.matchMedia;
  return {
    set(next: boolean) {
      dark = next;
      for (const l of [...listeners]) l();
    },
  };
}
