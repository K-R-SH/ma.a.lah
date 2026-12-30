import { Toaster as ArkToaster, createToaster, Toast } from "@ark-ui/react/toast";
import { Button } from "./Button";

/**
 * Says that something worked, or why a press did nothing. Errors and warnings are banners, which
 * stay until read.
 */
export const toaster = createToaster({ placement: "bottom", duration: 6000, gap: 8 });

export function Toaster() {
  return (
    <ArkToaster toaster={toaster} className="ml-toaster">
      {(toast) => (
        <Toast.Root className="ml-toast ml-toast--live">
          <Toast.Title>{toast.title}</Toast.Title>
          {toast.action ? (
            <Toast.ActionTrigger asChild>
              <Button variant="ghost" className="ml-toast__act">
                {toast.action.label}
              </Button>
            </Toast.ActionTrigger>
          ) : null}
          <Toast.CloseTrigger asChild>
            <Button variant="ghost" className="ml-toast__act">
              Dismiss
            </Button>
          </Toast.CloseTrigger>
        </Toast.Root>
      )}
    </ArkToaster>
  );
}
