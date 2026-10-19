import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Textarea } from "@/components/ui/textarea";
import { APP } from "@/config/about";
import { backend } from "@/lib/backend";
import { shortcutLabel } from "@/lib/platform";

// GitHub's issue form takes title and body in the URL; the learner pastes
// screenshots there, because attachments can't be pre-filled.
export function BugReportDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const [text, setText] = useState("");
  const [version, setVersion] = useState("");

  useEffect(() => {
    if (open && !version) void backend.appVersion().then(setVersion, () => setVersion("unknown"));
  }, [open, version]);

  const report = () => {
    const body = `${text}\n\n---\n${APP.name} ${version || "unknown version"}`;
    const query = new URLSearchParams({ title: "Bug report", body });
    void backend
      .openExternal(`${APP.repository}/issues/new?${query}`)
      .then(() => onOpenChange(false));
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Report a problem</DialogTitle>
          <DialogDescription>
            Type what went wrong. On the page that opens, click in the box and press{" "}
            <kbd>{shortcutLabel("CmdOrCtrl+V")}</kbd> to paste a screenshot, then press Submit.
          </DialogDescription>
        </DialogHeader>

        <Textarea
          value={text}
          onChange={(event) => setText(event.target.value)}
          placeholder="What did you try to do? What went wrong instead?"
          aria-label="What went wrong?"
          className="min-h-28"
        />

        <div className="flex justify-end gap-2">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={report} disabled={!text.trim()}>
            Report on GitHub
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
