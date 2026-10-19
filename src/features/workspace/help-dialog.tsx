import { IS_MAC, shortcutLabel } from "@/lib/platform";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

const TOPICS: { title: string; text: string }[] = [
  {
    title: "Write and run a program",
    text:
      "Type Python code in the big editor. Press {save} to save, then F5 to run. What the " +
      "program prints appears in Output below the editor. When the program asks a question, " +
      "type your answer beside it and press Enter.",
  },
  {
    title: "Fix mistakes, without doom",
    text:
      "When a program stops with a red note, the Assistant turns it into plain English: what " +
      "went wrong, and what to try next. It never blames you — every mistake teaches a rule.",
  },
  {
    title: "Watch a program run",
    text:
      "Run > Debug Slowly makes the program wait at every line, so " +
      "you can look around. The blue line shows where it waits. The bar above the editor shows the " +
      "variables and their values. Step with F6 (next line), F7 (follow a call), F8 (finish the " +
      "current function) and {continue} (run to the end).",
  },
  {
    title: "Write down everything",
    text:
      "Run menu > Record values on every line runs the whole program and remembers, for every " +
      "line, what every name held at that moment. The Bird's eye trace view shows the notes; " +
      "click a line to jump to it.",
  },
  {
    title: "Stop things",
    text:
      "The Stop button at the top ends your script and any children it started. " +
      "Use Stop shell inside Shell to end the Shell. {stop} and the Run menu stop " +
      "whichever tab is selected: Output or Shell. Send end-of-file closes that tab's input, " +
      "which ends programs that loop over input().",
  },
  {
    title: "Move around with the keyboard",
    text: "Use {editor} to return to your code and {shell} to open the Python Shell. Use Ctrl+Tab to switch files. Arrow keys move between tabs, menus, and view buttons. Open Settings with {settings} to change colors and text size.",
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
];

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
            Short answers about the everyday questions, local like everything else here.
          </DialogDescription>
        </DialogHeader>

        <div className="max-h-[60vh] space-y-4 overflow-y-auto pr-1">
          {TOPICS.map((topic) => (
            <section key={topic.title}>
              <h3 className="text-sm font-semibold">{topic.title}</h3>
              <p className="text-sm text-muted-foreground">
                {topic.text
                  .replace("{save}", shortcutLabel("CmdOrCtrl+S"))
                  .replace("{continue}", shortcutLabel("CmdOrCtrl+F12"))
                  .replace("{stop}", shortcutLabel("CmdOrCtrl+F2"))
                  .replace("{editor}", shortcutLabel(IS_MAC ? "CmdOrCtrl+Alt+1" : "Alt+E"))
                  .replace("{shell}", shortcutLabel(IS_MAC ? "CmdOrCtrl+Alt+2" : "Alt+S"))
                  .replace("{settings}", shortcutLabel("CmdOrCtrl+,"))}
              </p>
            </section>
          ))}
        </div>

        <div className="flex justify-end">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Close
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
