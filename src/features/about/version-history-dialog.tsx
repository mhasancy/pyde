import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { VERSIONS } from "@/config/versions";

export function VersionHistoryDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Version history</DialogTitle>
          <DialogDescription>What changed in each release of PyDE.</DialogDescription>
        </DialogHeader>
        <div className="max-h-[60vh] space-y-5 overflow-y-auto pr-1">
          {VERSIONS.map((release) => (
            <section key={release.version} className="space-y-2">
              <h3 className="text-sm font-semibold">
                Version {release.version}{" "}
                <span className="font-normal text-muted-foreground">· {release.date}</span>
              </h3>
              {release.summary && (
                <p className="text-sm text-muted-foreground">{release.summary}</p>
              )}
              {release.sections.map((section) => (
                <div key={section.title}>
                  <p className="text-xs font-medium tracking-wide text-muted-foreground uppercase">
                    {section.title}
                  </p>
                  <ul className="list-disc space-y-1 pl-5 text-sm">
                    {section.items.map((item) => (
                      <li key={item}>{item}</li>
                    ))}
                  </ul>
                </div>
              ))}
            </section>
          ))}
        </div>
      </DialogContent>
    </Dialog>
  );
}
