import { useState } from "react";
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
 * The same save sheet protects tab and window closes. Escape counts as Cancel.
 */
export function UnsavedDialog({
  names,
  onAnswer,
  onClosed,
}: {
  names: readonly string[] | null;
  onAnswer: (answer: UnsavedAnswer) => void;
  onClosed: () => void;
}) {
  // Keep the question unchanged while the closing animation finishes.
  const [shownNames, setShownNames] = useState(names);
  if (names !== null && names !== shownNames) setShownNames(names);
  return (
    <Dialog open={names !== null} onOpenChange={(open) => !open && onAnswer("cancel")}>
      <DialogContent
        showCloseButton={false}
        presentation="sheet"
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          onClosed();
        }}
      >
        <Logo aria-hidden className="mx-auto size-12" />
        <DialogHeader className="items-center border-b-0 pb-0 pr-0 text-center">
          <DialogTitle>Save your changes?</DialogTitle>
          <DialogDescription>
            {shownNames?.length === 1
              ? `"${shownNames[0]}" has changes you haven't saved yet.`
              : `${shownNames?.length ?? 0} files have changes you haven't saved yet.`}
          </DialogDescription>
        </DialogHeader>
        <DialogFooter className="border-t-0 pt-1">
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
