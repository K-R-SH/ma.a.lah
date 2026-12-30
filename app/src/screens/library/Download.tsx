import { Button } from "@/components/ds/Button";
import { Progress } from "@/components/ds/Progress";

/** The row of the module on its way: how far it is, and the way to stop it. */
export function Downloading({
  name,
  percent,
  onCancel,
}: {
  name: string;
  percent: number | undefined;
  onCancel: () => void;
}) {
  return (
    <>
      <Progress
        className="w-[150px]"
        label="Downloading"
        {...(percent === undefined ? {} : { value: percent })}
      />
      <Button size="sm" aria-label={`Cancel the download of ${name}`} onClick={onCancel}>
        Cancel
      </Button>
    </>
  );
}
