import { CopyIcon, MinusIcon, SquareIcon, XIcon } from "lucide-react";
import { useEffect, useState } from "react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import { backend } from "@/lib/backend";

/** One of the three Windows-style buttons: full height, square corners, no gap to the window edge. */
function Control({
  label,
  onClick,
  className,
  children,
}: {
  label: string;
  onClick: () => void;
  className?: string;
  children: ReactNode;
}) {
  return (
    <Button
      variant="ghost"
      size="icon"
      aria-label={label}
      onClick={onClick}
      className={cn("h-full w-11 rounded-none", className)}
    >
      {children}
    </Button>
  );
}

/**
 * Minimize / maximize / close, drawn by the UI because the window has no OS title bar. The window
 * itself is dragged from the toolbar (its drag region).
 */
export function WindowControls() {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void backend.onWindowResized(setMaximized).then((off) => (gone ? off() : (stop = off)));
    return () => {
      gone = true;
      stop?.();
    };
  }, []);

  return (
    <div className="flex h-full items-stretch">
      <Control label="Minimize" onClick={() => void backend.minimizeWindow()}>
        <MinusIcon />
      </Control>
      <Control
        label={maximized ? "Restore" : "Maximize"}
        onClick={() => void backend.toggleMaximizeWindow()}
      >
        {maximized ? <CopyIcon /> : <SquareIcon className="size-[17.5px]" />}
      </Control>
      <Control
        label="Close"
        onClick={() => void backend.closeWindow()}
        className="hover:bg-ctp-red hover:text-ctp-crust"
      >
        <XIcon className="size-[17.5px]" />
      </Control>
    </div>
  );
}
