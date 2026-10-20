import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

/**
 * The Run menu's "Visualize … with Python Tutor". PyDE keeps the privacy rule:
 * code never leaves this computer, so the online tutor is out. The local Bird's
 * eye trace and the Stack view answer the same questions.
 */
export function VisualizeDialog({
  open,
  onOpenChange,
  onShowBirdseye,
  onShowStack,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onShowBirdseye: () => void;
  onShowStack: () => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent showCloseButton={false} className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Visualize the program</DialogTitle>
          <DialogDescription>
            Your code never leaves this computer, so here is the offline way to do it:
          </DialogDescription>
        </DialogHeader>

        <ul className="list-disc divide-y pl-5 text-sm text-foreground [&>li]:py-3">
          <li>
            <b>Bird&rsquo;s eye trace</b> runs your program here and shows each variable&rsquo;s
            value on every line (Run menu).
          </li>
          <li>
            <b>Stack</b> and <b>Variables</b> show the same while a debug run is paused (Views
            dock).
          </li>
        </ul>

        <DialogFooter>
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Close
          </Button>
          <Button
            variant="outline"
            onClick={() => {
              onShowStack();
              onOpenChange(false);
            }}
          >
            Open Stack view
          </Button>
          <Button
            onClick={() => {
              onShowBirdseye();
              onOpenChange(false);
            }}
          >
            Trace my program
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
