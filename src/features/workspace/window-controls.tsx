import { Maximize2Icon, Minimize2Icon, MinusIcon, XIcon } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { toast } from "sonner";
import { backend } from "@/lib/backend";
import { IS_MAC } from "@/lib/platform";

function Light({
  label,
  onClick,
  className,
  children,
  disabled = false,
}: {
  label: string;
  onClick: () => Promise<void>;
  className: string;
  children: ReactNode;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={() =>
        void onClick().catch(() => toast.error("The window could not change. Try again."))
      }
      className="flex size-6 items-center justify-center rounded-full outline-none focus-visible:bg-accent focus-visible:text-accent-foreground disabled:pointer-events-none"
    >
      <span
        data-light
        className={`flex size-3.5 items-center justify-center rounded-full ring-1 ring-foreground/15 ring-inset ${disabled ? "bg-ctp-surface1" : className}`}
      >
        <span
          aria-hidden="true"
          className="opacity-0 group-hover/lights:opacity-100 group-focus-within/lights:opacity-100 [&_svg]:size-2.5 [&_svg]:stroke-[2.5] [&_svg]:text-window-glyph/70"
        >
          {children}
        </span>
      </span>
    </button>
  );
}

export function WindowControls({ utility = false }: { utility?: boolean }) {
  const [fullscreen, setFullscreen] = useState(false);
  useEffect(() => {
    let gone = false;
    let unlisten: (() => void) | undefined;
    void backend
      .onWindowState((state) => {
        if (gone) return;
        setFullscreen(state.fullscreen);
        document.documentElement.dataset.windowActive = String(state.focused);
      })
      .then(
        (off) => {
          if (gone) off();
          else unlisten = off;
        },
        () => {},
      );
    return () => {
      gone = true;
      unlisten?.();
    };
  }, []);
  if (IS_MAC && backend.kind === "desktop")
    return <span aria-hidden="true" className="w-[70px] shrink-0" />;
  return (
    <div data-window-lights className="group/lights flex shrink-0 items-center">
      <Light label="Close" onClick={() => backend.closeWindow()} className="bg-window-close">
        <XIcon />
      </Light>
      <Light
        label="Minimize"
        onClick={() => backend.minimizeWindow()}
        className="bg-window-minimize"
        disabled={utility}
      >
        <MinusIcon />
      </Light>
      <Light
        label={fullscreen ? "Exit full screen" : "Enter full screen"}
        onClick={() => backend.toggleFullscreenWindow()}
        className="bg-window-zoom"
        disabled={utility}
      >
        {fullscreen ? <Minimize2Icon /> : <Maximize2Icon />}
      </Light>
    </div>
  );
}
