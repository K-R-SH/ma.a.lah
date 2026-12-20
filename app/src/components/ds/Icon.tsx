import { cn } from "@/lib/utils";
import { ICON_PATHS, type IconName } from "./icons";

export function Icon({
  name,
  size = 20,
  className,
}: {
  name: IconName;
  size?: number;
  className?: string;
}) {
  // nosemgrep: maalah-app-no-raw-html -- the paths are the constants in icons.ts, never user input
  return (
    <svg
      className={cn("ml-icon", className)}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.7}
      strokeLinecap="square"
      strokeLinejoin="miter"
      aria-hidden="true"
      // biome-ignore lint/security/noDangerouslySetInnerHtml: the paths are the constants in icons.ts, never user input
      dangerouslySetInnerHTML={{ __html: ICON_PATHS[name] }}
    />
  );
}
