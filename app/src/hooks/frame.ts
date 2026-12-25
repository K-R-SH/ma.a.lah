import { useEffect, useMemo, useRef } from "react";

/**
 * Do work once, before the next frame is drawn: of the calls between two frames only the last
 * runs. `flush` runs it now.
 */
export function useNextFrame() {
  const work = useRef<(() => void) | null>(null);
  const frame = useRef(0);
  useEffect(() => () => cancelAnimationFrame(frame.current), []);
  return useMemo(() => {
    const flush = () => {
      cancelAnimationFrame(frame.current);
      frame.current = 0;
      const job = work.current;
      work.current = null;
      job?.();
    };
    const run = (job: () => void) => {
      work.current = job;
      if (!frame.current) frame.current = requestAnimationFrame(flush);
    };
    return { run, flush };
  }, []);
}
