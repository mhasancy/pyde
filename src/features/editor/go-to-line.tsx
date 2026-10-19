import { useState } from "react";
import type { RefObject } from "react";
import type { EditorView } from "@codemirror/view";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { toast } from "sonner";
import { showLine } from "./edit-commands";

/** Edit menu's "Go to line…": type a line number, jump there with the caret. */
export function GoToLineDialog({
  open,
  onOpenChange,
  viewRef,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  viewRef: RefObject<EditorView | null>;
}) {
  const [line, setLine] = useState("");

  const go = () => {
    const editor = viewRef.current;
    if (!editor) return;
    const number = Number(line);
    if (Number.isInteger(number) && number >= 1 && showLine(editor, number)) {
      onOpenChange(false);
      setLine("");
    } else {
      toast.error(`Type a line number from 1 to ${editor.state.doc.lines}.`);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent presentation="sheet" showCloseButton={false} className="sm:max-w-xs">
        <DialogHeader className="pr-0">
          <DialogTitle>Go to line</DialogTitle>
          <DialogDescription>Which line should the caret jump to?</DialogDescription>
        </DialogHeader>
        <Input
          value={line}
          onChange={(event) => setLine(event.target.value.replace(/[^\d]/g, ""))}
          onKeyDown={(event) => {
            if (event.key === "Enter") go();
          }}
          placeholder="Line number, e.g. 7"
          inputMode="numeric"
          aria-label="Line number"
          autoFocus
        />
        <DialogFooter>
          <Button variant="secondary" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={go} disabled={!line}>
            Go
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
