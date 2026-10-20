import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Kbd } from "@/components/ui/kbd";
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
      <DialogContent showCloseButton={false} className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Report a problem</DialogTitle>
          <DialogDescription>
            Tell us what happened. It opens a pre-filled report on GitHub for you to review.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-3">
          <label htmlFor="bug-report-text" className="block text-sm font-medium">
            What went wrong?
          </label>
          <Textarea
            id="bug-report-text"
            autoFocus
            value={text}
            onChange={(event) => setText(event.target.value)}
            onKeyDown={(event) => {
              if ((event.ctrlKey || event.metaKey) && event.key === "Enter" && text.trim())
                report();
            }}
            placeholder="What did you try to do? What happened instead?"
            className="max-h-60 min-h-28 max-w-full resize-none overflow-y-auto [overflow-wrap:anywhere]"
          />
          <p className="text-xs text-muted-foreground">
            To add a screenshot, click in the box on the GitHub page and press{" "}
            <Kbd>{shortcutLabel("CmdOrCtrl+V")}</Kbd>, then press Submit. {APP.name} {version} is
            included automatically.
          </p>
        </div>

        <DialogFooter>
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={report} disabled={!text.trim()}>
            Report on GitHub
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
