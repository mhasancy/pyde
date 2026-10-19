import { MinusIcon, PlusIcon, XIcon } from "lucide-react";
import type { ReactNode } from "react";
import { backend } from "@/lib/backend";

/** One macOS "traffic light": a 14px dot whose glyph shows while the group is hovered. */
function Light({
  label,
  onClick,
  className,
  children,
}: {
  label: string;
  onClick: () => void;
  className: string;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={`flex size-3.5 items-center justify-center rounded-full ring-1 ring-black/15 ring-inset outline-none focus-visible:ring-2 focus-visible:ring-ring ${className}`}
    >
      <span className="opacity-0 group-hover/lights:opacity-100 group-focus-within/lights:opacity-100 [&_svg]:size-2.5 [&_svg]:stroke-[3] [&_svg]:text-black/55">
        {children}
      </span>
    </button>
  );
}

/**
 * Close / minimize / zoom as macOS traffic lights, drawn by the UI because the window has no OS
 * title bar. The window itself is dragged from the title bar row (its drag region).
 */
export function WindowControls() {
  return (
    <div className="group/lights flex items-center gap-2">
      <Light label="Close" onClick={() => void backend.closeWindow()} className="bg-[#ff5f57]">
        <XIcon />
      </Light>
      <Light
        label="Minimize"
        onClick={() => void backend.minimizeWindow()}
        className="bg-[#febc2e]"
      >
        <MinusIcon />
      </Light>
      <Light
        label="Zoom"
        onClick={() => void backend.toggleMaximizeWindow()}
        className="bg-[#28c840]"
      >
        <PlusIcon />
      </Light>
    </div>
  );
}
