import { useEffect, useState } from "react";
import { MailIcon, MessageCircleIcon } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Textarea } from "@/components/ui/textarea";
import { APP, AUTHOR } from "@/config/about";
import { backend } from "@/lib/backend";

// Feedback goes straight to the author by email or WhatsApp: no accounts needed.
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

  const message = `${text.trim()}\n\n---\n${APP.name} ${version || "unknown version"}`;
  const send = (url: string) => {
    void backend
      .openExternal(url)
      .then(() => onOpenChange(false))
      .catch(() => toast.error("Could not open that app. Use Copy instead."));
  };
  const copy = () =>
    void navigator.clipboard.writeText(message).then(
      () => toast.success("Copied. Paste it into a message to the author."),
      () => toast.error("Could not copy"),
    );

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent showCloseButton={false} className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Send feedback</DialogTitle>
          <DialogDescription>
            Tell the author what happened. You choose how to send it, and no account is needed.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-3">
          <label htmlFor="bug-report-text" className="block text-sm font-medium">
            What went wrong, or what would you like?
          </label>
          <Textarea
            id="bug-report-text"
            autoFocus
            value={text}
            onChange={(event) => setText(event.target.value)}
            placeholder="What did you try to do? What happened instead?"
            className="max-h-60 min-h-28 max-w-full resize-none overflow-y-auto [overflow-wrap:anywhere]"
          />
          <p className="text-xs text-muted-foreground">
            {APP.name} {version} is added automatically. You can attach a screenshot in the email or
            WhatsApp chat.
          </p>
        </div>

        <DialogFooter className="flex-wrap">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button variant="outline" onClick={copy} disabled={!text.trim()}>
            Copy
          </Button>
          <Button
            variant="outline"
            disabled={!text.trim()}
            onClick={() =>
              send(`https://wa.me/${AUTHOR.whatsapp}?text=${encodeURIComponent(message)}`)
            }
          >
            <MessageCircleIcon /> WhatsApp
          </Button>
          <Button
            disabled={!text.trim()}
            onClick={() =>
              send(
                `mailto:${AUTHOR.email}?subject=${encodeURIComponent(`${APP.name} feedback`)}&body=${encodeURIComponent(message)}`,
              )
            }
          >
            <MailIcon /> Email
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
