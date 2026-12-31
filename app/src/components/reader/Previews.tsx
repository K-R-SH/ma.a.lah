import { FloatingPanel } from "@ark-ui/react/floating-panel";
import { Portal } from "@ark-ui/react/portal";
import { useQuery } from "@tanstack/react-query";
import {
  createContext,
  type KeyboardEvent,
  type ReactNode,
  useCallback,
  useContext,
  useMemo,
  useRef,
  useState,
} from "react";
import { useLocation, useNavigate } from "react-router-dom";
import { Button } from "@/components/ds/Button";
import { Icon } from "@/components/ds/Icon";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { readPath } from "@/lib/place";

/** One preview on show. */
interface Preview {
  /** Which Bible was asked, and for what: a passage is previewed once. */
  id: string;
  module: string;
  target: string;
  /** Where the focus goes when it closes. */
  returnTo: HTMLElement | null;
}

interface Previewing {
  /** Open the preview of a passage: `target` is its OSIS references. */
  open: (module: string, target: string) => void;
  /** Whether that preview is on show. */
  isOpen: (module: string, target: string) => boolean;
}

const PreviewContext = createContext<Previewing>({ open: () => {}, isOpen: () => false });

export const usePreviews = () => useContext(PreviewContext);

/**
 * Holds the previews of referenced passages, above the screens: they stay until closed, while
 * the text under them is scrolled or changed.
 */
export function PreviewProvider({ children }: { children: ReactNode }) {
  const [previews, setPreviews] = useState<Preview[]>([]);
  const value = useMemo<Previewing>(
    () => ({
      open: (module, target) => {
        const id = `${module} ${target}`;
        const returnTo =
          document.activeElement instanceof HTMLElement ? document.activeElement : null;
        const panel = [...document.querySelectorAll<HTMLElement>("[data-preview]")].find(
          (el) => el.getAttribute("data-preview") === id,
        );
        if (panel) {
          // Already open: brought to the front, and back to its size.
          if (panel.hasAttribute("data-minimized"))
            panel.querySelector<HTMLElement>('[aria-label="Restore"]')?.click();
          panel.focus();
          return;
        }
        setPreviews((all) =>
          all.some((p) => p.id === id) ? all : [...all, { id, module, target, returnTo }],
        );
      },
      isOpen: (module, target) => previews.some((p) => p.id === `${module} ${target}`),
    }),
    [previews],
  );
  return (
    <PreviewContext.Provider value={value}>
      {children}
      {previews.map((preview, i) => (
        <PreviewPanel
          key={preview.id}
          preview={preview}
          order={i}
          onClose={() => setPreviews((all) => all.filter((p) => p.id !== preview.id))}
        />
      ))}
    </PreviewContext.Provider>
  );
}

const STEP = 24;
const MIN = { width: 240, height: 180 };

/** Where the next preview opens: each a little lower and to the side of the one before. */
function firstRect(order: number, phone: boolean) {
  const width = phone ? window.innerWidth - 48 : 380;
  const height = Math.min(300, Math.round(window.innerHeight * 0.45));
  // Far enough down that the title bar of the one before stays in reach.
  const step = (order % 5) * 56;
  const x = phone ? 24 : Math.max(16, window.innerWidth - width - 56 - step);
  const y = Math.max(16, Math.min(window.innerHeight - height - 72, 200 + step));
  return { size: { width, height }, position: { x, y } };
}

function PreviewPanel({
  preview,
  order,
  onClose,
}: {
  preview: Preview;
  order: number;
  onClose: () => void;
}) {
  const api = useApi();
  const navigate = useNavigate();
  const { pathname, search } = useLocation();
  const phone = useMediaQuery(PHONE);
  const [first] = useState(() => firstRect(order, phone));
  const passage = useQuery({
    queryKey: ["passage", preview.module, preview.target],
    queryFn: () => api.passageText(preview.module, preview.target),
  });
  const found = passage.data;
  const title = found?.label ?? (passage.error ? "Passage" : "Loading…");

  // The panel takes the focus once it is on the page. A portal puts it there a turn late, and
  // Ark gives no focus to a panel that starts open.
  const focused = useRef(false);
  const content = useRef<HTMLDivElement | null>(null);
  const takeFocus = useCallback((panel: HTMLDivElement | null) => {
    content.current = panel;
    if (!panel || focused.current) return;
    focused.current = true;
    requestAnimationFrame(() => panel.focus());
  }, []);

  // Minimise and Restore take each other's place, and the focus goes with them.
  const keepFocus = (minimized: boolean) => {
    const panel = content.current;
    const held = document.activeElement;
    if (!panel?.contains(held)) return;
    requestAnimationFrame(() => {
      if (held !== document.activeElement && document.activeElement !== document.body) return;
      if (held?.closest("[hidden]"))
        panel
          .querySelector<HTMLElement>(`[aria-label="${minimized ? "Restore" : "Minimise"}"]`)
          ?.focus();
    });
  };

  const openPassage = (to: string) => {
    // Twice over would leave a step of Back that goes nowhere.
    if (to !== `${pathname}${search}`) navigate(to);
  };

  const close = () => {
    preview.returnTo?.focus();
    onClose();
  };

  return (
    <FloatingPanel.Root
      defaultOpen
      closeOnEscape
      strategy="fixed"
      defaultSize={first.size}
      defaultPosition={first.position}
      minSize={MIN}
      persistRect
      onStageChange={(e) => keepFocus(e.stage === "minimized")}
      onOpenChange={(e) => {
        if (!e.open) close();
      }}
    >
      <Portal>
        <FloatingPanel.Positioner className="ml-float">
          <FloatingPanel.Content
            ref={takeFocus}
            data-preview={preview.id}
            className="ml-float__panel"
          >
            <FloatingPanel.DragTrigger>
              <FloatingPanel.Header className="ml-float__head">
                <Icon name="grip" size={16} />
                <FloatingPanel.Title className="ml-float__title">{title}</FloatingPanel.Title>
                <FloatingPanel.Control className="flex">
                  <FloatingPanel.StageTrigger
                    stage="minimized"
                    aria-label="Minimise"
                    className="ml-btn ml-btn--icon ml-btn--ghost"
                  >
                    <Icon name="minimise" size={18} />
                  </FloatingPanel.StageTrigger>
                  <FloatingPanel.StageTrigger
                    stage="default"
                    aria-label="Restore"
                    className="ml-btn ml-btn--icon ml-btn--ghost"
                  >
                    <Icon name="restore" size={18} />
                  </FloatingPanel.StageTrigger>
                  <FloatingPanel.CloseTrigger
                    aria-label="Close preview"
                    className="ml-btn ml-btn--icon ml-btn--ghost"
                  >
                    <Icon name="x" size={18} />
                  </FloatingPanel.CloseTrigger>
                </FloatingPanel.Control>
              </FloatingPanel.Header>
            </FloatingPanel.DragTrigger>
            <FloatingPanel.Body className="ml-float__body">
              {found ? (
                <>
                  <p className="ml-float__text">
                    {found.verses.map((v) => (
                      <span key={`${v.chapter}.${v.verse}`}>
                        {found.verses.length > 1 ? <sup>{v.verse}</sup> : null}
                        {v.text}{" "}
                      </span>
                    ))}
                    {found.more ? "…" : null}
                  </p>
                  <div>
                    <Button
                      size="sm"
                      onClick={() => openPassage(readPath(found.module, found.place))}
                    >
                      Open passage
                    </Button>
                  </div>
                </>
              ) : passage.error ? (
                <p role="alert">{toIpcError(passage.error).message}</p>
              ) : null}
            </FloatingPanel.Body>
            <CornerResize />
            {(["e", "s", "w", "n"] as const).map((axis) => (
              <FloatingPanel.ResizeTrigger key={axis} axis={axis} className="ml-float__edge" />
            ))}
          </FloatingPanel.Content>
        </FloatingPanel.Positioner>
      </Portal>
    </FloatingPanel.Root>
  );
}

/** The corner that resizes, by drag or with the arrow keys. */
function CornerResize() {
  return (
    <FloatingPanel.Context>
      {(panel) => (
        <FloatingPanel.ResizeTrigger axis="se" asChild>
          <button
            type="button"
            aria-label="Resize preview with the arrow keys"
            className="ml-float__corner"
            onKeyDown={(e: KeyboardEvent) => {
              const by = {
                ArrowRight: [STEP, 0],
                ArrowLeft: [-STEP, 0],
                ArrowDown: [0, STEP],
                ArrowUp: [0, -STEP],
              }[e.key];
              if (!by) return;
              e.preventDefault();
              const [dx = 0, dy = 0] = by;
              panel.setSize({
                width: Math.max(MIN.width, panel.size.width + dx),
                height: Math.max(MIN.height, panel.size.height + dy),
              });
            }}
          />
        </FloatingPanel.ResizeTrigger>
      )}
    </FloatingPanel.Context>
  );
}
