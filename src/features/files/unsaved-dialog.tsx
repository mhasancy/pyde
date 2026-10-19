import { Button } from "@/components/ui/button";
import { Logo } from "@/components/logo";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { UnsavedAnswer } from "./use-close-guard";

/**
 * "Save your changes?" for the window close button. Hidden while `names` is null. Closing it any
 * other way (Esc) counts as Cancel, so the window stays open.
 */
export function UnsavedDialog({
  names,
  onAnswer,
}: {
  names: readonly string[] | null;
  onAnswer: (answer: UnsavedAnswer) => void;
}) {
  return (
    <Dialog open={names !== null} onOpenChange={(open) => !open && onAnswer("cancel")}>
      <DialogContent showCloseButton={false} presentation="sheet">
        <Logo aria-hidden className="mx-auto size-12" />
        <DialogHeader className="items-center pr-0 text-center">
          <DialogTitle>Save your changes?</DialogTitle>
          <DialogDescription>
            {names?.length === 1
              ? `"${names[0]}" has changes you haven't saved yet.`
              : `${names?.length} files have changes you haven't saved yet.`}
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="ghost" className="mr-auto" onClick={() => onAnswer("discard")}>
            Don't save
          </Button>
          <Button variant="secondary" autoFocus onClick={() => onAnswer("cancel")}>
            Cancel
          </Button>
          <Button onClick={() => onAnswer("save")}>Save and close</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
