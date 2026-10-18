import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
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
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onShowBirdseye: () => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Visualize the program</DialogTitle>
          <DialogDescription>
            That tool would send your code to a website. PyDE never sends your code anywhere, so
            here is what works on this computer instead.
          </DialogDescription>
        </DialogHeader>

        <ul className="list-disc space-y-1 pl-5 text-sm">
          <li>
            <b>Bird&rsquo;s eye trace</b> (Run menu &gt; step with view of values) runs your program
            and remembers the value of every name on every line. It is this dialog&rsquo;s offline
            twin.
          </li>
          <li>
            <b>Stack</b> and <b>Variables</b> (Views dock) show the calls and the values while a
            debug run waits at a line.
          </li>
        </ul>

        <div className="flex justify-end gap-2">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Close
          </Button>
          <Button
            onClick={() => {
              onShowBirdseye();
              onOpenChange(false);
            }}
          >
            Trace my program
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
