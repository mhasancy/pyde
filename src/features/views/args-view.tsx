import { Hint } from "./hint";

/** Thonny's "Program arguments": the words the program reads in its sys.argv. */
export function ArgsView({
  value,
  onChange,
  onRun,
}: {
  value: string;
  onChange: (line: string) => void;
  onRun: () => void;
}) {
  return (
    <div aria-label="Program arguments" className="flex min-h-0 flex-1 flex-col gap-2 p-2">
      <Hint>
        Words for your program, given in quotes for text with spaces. They arrive in
        <code className="mx-1 rounded-sm bg-muted px-1 py-0.5 font-mono text-xs">sys.argv</code>
        at the next run.
      </Hint>
      <label className="flex flex-col gap-1 text-sm">
        <span className="text-muted-foreground">Arguments</span>
        <input
          value={value}
          onChange={(event) => onChange(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") onRun();
          }}
          placeholder='5 --fast "my file.txt"'
          className="w-full rounded-md border bg-background px-2 py-1.5 font-mono text-sm outline-none focus:ring-2 focus:ring-ring"
        />
      </label>
      <button
        type="button"
        onClick={onRun}
        className="self-start rounded-md border px-2 py-1 text-sm hover:bg-accent"
      >
        Run with these words
      </button>
      <div className="min-h-0 flex-1" />
    </div>
  );
}
