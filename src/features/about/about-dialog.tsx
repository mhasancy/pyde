import { GlobeIcon, MailIcon, MapPinIcon, ScaleIcon } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Logo } from "@/components/logo";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Separator } from "@/components/ui/separator";
import { APP, AUTHOR, BUILT_WITH } from "@/config/about";
import { backend } from "@/lib/backend";

function GithubIcon(props: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden fill="currentColor" {...props}>
      <path d="M12 .5a11.5 11.5 0 0 0-3.64 22.41c.58.1.79-.25.79-.56v-2c-3.2.7-3.88-1.37-3.88-1.37-.52-1.33-1.28-1.69-1.28-1.69-1.05-.71.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.17 1.18a11 11 0 0 1 5.77 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.84 1.19 3.1 0 4.42-2.69 5.39-5.26 5.68.41.36.78 1.06.78 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 12 .5Z" />
    </svg>
  );
}

function LinkRow({ icon, label, href }: { icon: ReactNode; label: string; href: string }) {
  return (
    <button
      type="button"
      onClick={() => void backend.openExternal(href)}
      className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
    >
      {icon}
      <span className="truncate">{label}</span>
    </button>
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

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader className="items-center text-center">
          <Logo className="size-14" />
          <DialogTitle className="text-xl">{APP.name}</DialogTitle>
          <DialogDescription>{APP.tagline}</DialogDescription>
          {version && <Badge variant="secondary">Version {version}</Badge>}
        </DialogHeader>

        <Separator />

        <section aria-labelledby="about-author" className="space-y-2">
          <p
            id="about-author"
            className="text-xs font-medium tracking-wide text-muted-foreground uppercase"
          >
            Made by
          </p>
          <div className="flex items-center gap-3">
            <div className="flex size-11 items-center justify-center rounded-full bg-primary/15 font-semibold text-primary">
              {AUTHOR.name
                .split(/\s+/)
                .filter((part) => /^[A-Z]/.test(part))
                .slice(-2)
                .map((part) => part[0])
                .join("")}
            </div>
            <div className="min-w-0">
              <p className="font-medium">{AUTHOR.name}</p>
              <p className="text-sm text-muted-foreground">{AUTHOR.role}</p>
            </div>
          </div>
          <div className="grid gap-0.5">
            <div className="flex items-center gap-2 px-2 py-1.5 text-sm text-muted-foreground">
              <MapPinIcon className="size-4" />
              {AUTHOR.location}
            </div>
            <LinkRow
              icon={<GithubIcon className="size-4" />}
              label={AUTHOR.github.replace(/^https?:\/\//, "")}
              href={AUTHOR.github}
            />
            <LinkRow
              icon={<GlobeIcon className="size-4" />}
              label={AUTHOR.website.replace(/^https?:\/\//, "")}
              href={AUTHOR.website}
            />
            {AUTHOR.email && (
              <LinkRow
                icon={<MailIcon className="size-4" />}
                label={AUTHOR.email}
                href={`mailto:${AUTHOR.email}`}
              />
            )}
          </div>
        </section>

        <Separator />

        <div className="space-y-2 text-sm text-muted-foreground">
          <p className="flex items-center gap-2">
            <ScaleIcon className="size-4" /> {APP.license} License · open source
          </p>
          <p>Built with {BUILT_WITH.join(", ")}.</p>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => void backend.openExternal(APP.repository)}>
            <GithubIcon className="size-4" /> Source code
          </Button>
          <Button onClick={() => onOpenChange(false)}>Close</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
