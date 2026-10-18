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
      "Type Python code in the big editor. Press Ctrl+S to save, then F5 to run. What the " +
      "program prints appears in the Shell (Output) below the editor. The empty box there is " +
      "where the program asks you to type your answer.",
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
      "Run menu > Debug current script, nice and slow makes the program wait at every line, so " +
      "you can look around. The blue line shows where it waits. The DebugBar names the " +
      "variables and their values. Step with F6 (next line), F7 (follow a call), F8 (finish the " +
      "current function) and Ctrl+F12 (run to the end).",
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
      "Ctrl+F2 (or the stop button, or Run > Interrupt) ends the running program and any " +
      "children it started. Run > Send end-of-file closes the program's input, which ends " +
      "programs that loop over input().",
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
              <p className="text-sm text-muted-foreground">{topic.text}</p>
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
