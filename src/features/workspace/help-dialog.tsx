import { IS_MAC, shortcutLabel } from "@/lib/platform";
import { Kbd } from "@/components/ui/kbd";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

const GROUPS: { heading: string; topics: { title: string; text: string }[] }[] = [
  {
    heading: "Getting started",
    topics: [
      {
        title: "Write and run a program",
        text:
          "Type Python code in the big editor. Press {save} to save, then F5 to run. What the " +
          "program prints appears in Output below the editor. When the program asks a question, " +
          "type your answer beside it and press Enter.",
      },
      {
        title: "Understand an error",
        text:
          "When a program stops with a red note, the Assistant turns it into plain English: what " +
          "went wrong, and what to try next. It never blames you — every mistake teaches a rule.",
      },
    ],
  },
  {
    heading: "Running and debugging",
    topics: [
      {
        title: "Watch a program run",
        text:
          "Run > Debug Slowly makes the program wait at every line, so " +
          "you can look around. The blue line shows where it waits. The bar above the editor shows the " +
          "variables and their values. Step with F6 (next line), F7 (follow a call), F8 (finish the " +
          "current function) and {continue} (run to the end).",
      },
      {
        title: "Record values",
        text:
          "Run > Record Values on Every Line runs your program and remembers values as each line runs. " +
          "It stops taking notes after 500 steps. The Bird's eye trace view shows the notes; " +
          "click a line to jump to it.",
      },
      {
        title: "Stop things",
        text:
          "The Stop button at the top ends your script and any children it started. " +
          "Use Stop shell inside Shell to end the Shell. {stop} and the Run menu stop " +
          "whichever tab is selected: Output or Shell. Send end-of-file tells the selected program " +
          "there is no more input. If it uses input(), it may show EOFError.",
      },
    ],
  },
  {
    heading: "Around the app",
    topics: [
      {
        title: "Move around with the keyboard",
        text: "Use {editor} to return to your code and {shell} to open the Python Shell. Press Escape, then Tab to move out of the editor. Use Ctrl+Tab to switch files. Arrow keys move between tabs, menus, and view buttons. Open Settings with {settings} to change colors and text size.",
      },
      {
        title: "Extra libraries",
        text:
          "Tools > Manage packages lists the libraries pip installed for you. Install a package by " +
          "name — pip works in its own console window and reports there.",
      },
      {
        title: "Your privacy",
        text:
          "PyDE never sends your code, files or error messages to the internet. The optional tutor " +
          "runs on this computer only (it waits until you choose a local model).",
      },
    ],
  },
];

const KEYS: Record<string, string> = {
  save: shortcutLabel("CmdOrCtrl+S"),
  continue: shortcutLabel("CmdOrCtrl+F12"),
  stop: shortcutLabel("CmdOrCtrl+F2"),
  editor: shortcutLabel(IS_MAC ? "CmdOrCtrl+Alt+1" : "Alt+E"),
  shell: shortcutLabel(IS_MAC ? "CmdOrCtrl+Alt+2" : "Alt+S"),
  settings: shortcutLabel("CmdOrCtrl+,"),
};

/** Turns {token} placeholders into key caps so shortcuts stand out from the prose. */
function withKeys(text: string) {
  return text.split(/(\{\w+\})/).map((part, i) => {
    const key = KEYS[part.slice(1, -1)];
    return key && part.startsWith("{") ? <Kbd key={i}>{key}</Kbd> : part;
  });
}

/** Help > Help contents. Local, plain-English, no jargon warning labels. */
export function HelpDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>Help contents</DialogTitle>
          <DialogDescription>
            Find out how to run programs, fix errors and change settings.
          </DialogDescription>
        </DialogHeader>

        <div className="max-h-[65vh] space-y-5 overflow-y-auto pr-2">
          {GROUPS.map((group) => (
            <section key={group.heading} aria-labelledby={`help-${group.heading}`}>
              <h3
                id={`help-${group.heading}`}
                className="mb-2 border-b pb-1 text-xs font-medium uppercase tracking-wide text-muted-foreground"
              >
                {group.heading}
              </h3>
              <dl className="space-y-3">
                {group.topics.map((topic) => (
                  <div key={topic.title}>
                    <dt className="text-sm font-semibold">{topic.title}</dt>
                    <dd className="text-sm leading-relaxed text-muted-foreground">
                      {withKeys(topic.text)}
                    </dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </div>
      </DialogContent>
    </Dialog>
  );
}
