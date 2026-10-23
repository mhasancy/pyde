import { CopyIcon, GlobeIcon, MailIcon, MessageCircleIcon, ScaleIcon } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Logo } from "@/components/logo";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Separator } from "@/components/ui/separator";
import { toast } from "sonner";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { APP, AUTHOR } from "@/config/about";
import { backend } from "@/lib/backend";

function LinkedinIcon(props: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden fill="currentColor" className="size-4" {...props}>
      <path d="M20.45 20.45h-3.56v-5.57c0-1.33-.03-3.04-1.85-3.04-1.86 0-2.14 1.45-2.14 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.46v6.28ZM5.34 7.43a2.06 2.06 0 1 1 0-4.12 2.06 2.06 0 0 1 0 4.12ZM7.12 20.45H3.56V9h3.56v11.45ZM22.22 0H1.77C.79 0 0 .77 0 1.73v20.54C0 23.23.79 24 1.77 24h20.45c.98 0 1.78-.77 1.78-1.73V1.73C24 .77 23.2 0 22.22 0Z" />
    </svg>
  );
}

function LinkButton({ icon, label, href }: { icon: ReactNode; label: string; href: string }) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          variant="outline"
          size="icon"
          className="size-9"
          aria-label={label}
          onClick={() => void backend.openExternal(href)}
        >
          {icon}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}

function CopyButton({ text, what }: { text: string; what: string }) {
  return (
    <Button
      variant="ghost"
      size="icon"
      className="size-6"
      aria-label={`Copy ${what}`}
      title={`Copy ${what}`}
      onClick={() =>
        void navigator.clipboard.writeText(text).then(
          () => toast.success("Copied"),
          () => toast.error("Could not copy"),
        )
      }
    >
      <CopyIcon className="size-3.5" />
    </Button>
  );
}

export function AboutDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const [version, setVersion] = useState<string>("");
  useEffect(() => {
    if (open && !version) void backend.appVersion().then(setVersion, () => setVersion("unknown"));
  }, [open, version]);

  // Paste-ready details for bug reports.
  const details = `${APP.name} ${version || "unknown"}
${navigator.userAgent}`;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="gap-3 sm:max-w-[26.5rem]">
        <DialogHeader className="items-center gap-1 border-b-0 pb-0 pr-0 text-center">
          <Logo className="size-14" />
          <DialogTitle className="text-xl">{APP.name}</DialogTitle>
          <p className="flex items-center gap-1 text-sm text-muted-foreground">
            Version {version || "…"}
            <CopyButton text={details} what="Version info" />
          </p>
          <DialogDescription>{APP.tagline}</DialogDescription>
        </DialogHeader>

        <Separator />

        <section className="space-y-2">
          <div className="flex items-center justify-center gap-2">
            <LinkButton
              icon={<MessageCircleIcon />}
              label="WhatsApp"
              href={`https://wa.me/${AUTHOR.whatsapp}`}
            />
            <LinkButton icon={<MailIcon />} label="Email" href={`mailto:${AUTHOR.email}`} />
            <span aria-hidden className="mx-1 h-5 w-px bg-border" />
            <LinkButton icon={<GlobeIcon />} label="Website" href={AUTHOR.website} />
            <LinkButton icon={<LinkedinIcon />} label="LinkedIn" href={AUTHOR.linkedin} />
          </div>
          <div className="flex flex-wrap items-center justify-center gap-x-3 text-sm text-muted-foreground">
            {[AUTHOR.email, `+${AUTHOR.whatsapp}`].map((text) => (
              <span key={text} data-selectable className="flex items-center gap-0.5">
                {text}
                <CopyButton text={text} what={text} />
              </span>
            ))}
          </div>
        </section>

        <Separator />

        <div className="space-y-3 text-center text-sm text-muted-foreground">
          <p>
            © {APP.copyrightYear} {AUTHOR.name}
          </p>
          <p className="flex items-center justify-center gap-1.5">
            Released under the
            <span className="inline-flex items-center gap-1 rounded-md border bg-muted px-1.5 py-0.5 font-medium text-foreground">
              <ScaleIcon className="size-3" aria-hidden />
              {APP.license} License
            </span>
          </p>
        </div>
      </DialogContent>
    </Dialog>
  );
}
