import { type DefaultOptions, QueryClient } from "@tanstack/react-query";

/**
 * Every query and mutation here calls a command in the same app, so none waits for the browser to
 * be online. By default React Query would hold them back, and a download cancelled while offline
 * would still start later.
 */
export function createQueryClient(queries: DefaultOptions["queries"] = {}) {
  return new QueryClient({
    defaultOptions: {
      queries: { retry: false, networkMode: "always", ...queries },
      mutations: { retry: false, networkMode: "always" },
    },
  });
}
