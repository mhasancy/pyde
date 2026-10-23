import {
  CircleCheckIcon,
  CpuIcon,
  Loader2Icon,
  OctagonAlertIcon,
  RefreshCwIcon,
  SparklesIcon,
  TriangleAlertIcon,
} from "lucide-react";
import { useEffect, useState } from "react";
import { RichText } from "@/components/rich-text";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Separator } from "@/components/ui/separator";
import type { RunState } from "@/features/runner/use-runner";
import { backend, type LocalModelStatus } from "@/lib/backend";
import { errorText } from "@/lib/utils";
import type { ErrorReport, Explanation, ValueInfo } from "./explain";
import { buildTutorPrompt, selectedTutorModel } from "./local-model";

interface AssistantPanelProps {
  state: RunState;
  report: ErrorReport | null;
  explanation: Explanation | null;
  /** The code that produced `report`, for the local model prompt. */
  code: string;
  pythonProblem: string | null;
  localModel: string;
  onLocalModelChange: (model: string) => void;
}

export function AssistantPanel(props: AssistantPanelProps) {
  const { state, explanation, pythonProblem } = props;
  return (
    <aside aria-label="Assistant" className="flex h-full min-h-0 flex-col">
      <div className="min-h-0 flex-1 space-y-4 overflow-auto p-4">
        {pythonProblem && (
          <Alert variant="destructive">
            <TriangleAlertIcon />
            <AlertTitle>Python not found</AlertTitle>
            <AlertDescription>
              <p>{pythonProblem}</p>
              <Button
                size="sm"
                variant="outline"
                className="mt-2"
                onClick={() => void backend.openExternal("https://www.python.org/downloads/")}
              >
                Download Python
              </Button>
            </AlertDescription>
          </Alert>
        )}
        {explanation ? (
          <ExplanationView {...props} explanation={explanation} />
        ) : state === "starting" ? (
          <Status title="Starting your program…">
            Python is getting ready. Output will appear below the editor.
          </Status>
        ) : state === "running" ? (
          <Status title="Program running">
            Read its output below. If it asks a question, type your answer there and press Enter.
          </Status>
        ) : state === "failed" ? (
          <Status
            icon={<TriangleAlertIcon className="text-ctp-red" />}
            title="The program could not finish"
          >
            Read the message in Output for details. Check it before running again.
          </Status>
        ) : state === "finished" ? (
          <Status
            icon={<CircleCheckIcon className="text-ctp-green" />}
            title="No errors. Nice work!"
          >
            Change something and run it again to experiment.
          </Status>
        ) : state === "stopped" ? (
          <Status icon={<OctagonAlertIcon className="text-ctp-yellow" />} title="Program stopped">
            If it never finished on its own, look for a <code className="font-mono">while</code>{" "}
            loop whose condition never becomes False.
          </Status>
        ) : (
          <Status title="Ready when you are">
            Run your program with <Kbd>F5</Kbd>. If something goes wrong, you'll get a plain-English
            explanation here, with hints to fix it yourself.
          </Status>
        )}
      </div>
    </aside>
  );
}

function Status({
  icon,
  title,
  children,
}: {
  icon?: React.ReactNode;
  title: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex gap-3 px-1 py-2">
      {icon && <div className="mt-0.5 [&_svg]:size-5">{icon}</div>}
      <div className="space-y-1">
        <p className="font-medium">{title}</p>
        <p className="text-sm text-muted-foreground">{children}</p>
      </div>
    </div>
  );
}

function ExplanationView({
  explanation,
  report,
  code,
  localModel,
  onLocalModelChange,
}: AssistantPanelProps & { explanation: Explanation }) {
  const values: ValueInfo[] = report?.values.length ? report.values : (report?.locals ?? []);
  return (
    <article className="space-y-4">
      <div className="space-y-2">
        <div className="flex flex-wrap items-center gap-2">
          <Badge variant="destructive">{explanation.errorType}</Badge>
          {explanation.line && <Badge variant="outline">Line {explanation.line}</Badge>}
        </div>
        <h3 className="text-base leading-snug font-semibold">
          <RichText text={explanation.title} />
        </h3>
        <p className="text-sm text-muted-foreground">
          <RichText text={explanation.summary} />
        </p>
      </div>

      {explanation.steps.length > 0 && (
        <section className="space-y-2">
          <h4 className="text-sm font-semibold text-foreground">How to fix it</h4>
          <ol className="space-y-2">
            {explanation.steps.map((step, index) => (
              <li key={index} className="flex gap-2 text-sm">
                <span className="flex size-5 shrink-0 items-center justify-center rounded-full bg-primary/15 text-xs font-semibold text-primary">
                  {index + 1}
                </span>
                <RichText text={step} />
              </li>
            ))}
          </ol>
        </section>
      )}

      {explanation.example && (
        <section className="space-y-2">
          <h4 className="text-sm font-semibold text-foreground">Example</h4>
          <div className="grid gap-2">
            <CodeSample label="Instead of" tone="wrong" code={explanation.example.wrong} />
            <CodeSample label="Write" tone="right" code={explanation.example.right} />
          </div>
        </section>
      )}

      {values.length > 0 && (
        <section className="space-y-2">
          <h4 className="text-sm font-semibold text-foreground">
            {report?.values.length ? "Values on that line" : "Variables when it stopped"}
          </h4>
          <div className="overflow-hidden rounded-lg border">
            <table className="w-full text-left font-mono text-xs">
              <tbody>
                {values.map((value) => (
                  <tr key={value.name} className="border-b last:border-0">
                    <td className="w-px bg-muted/40 px-2 py-1.5 font-medium whitespace-nowrap">
                      {value.name}
                    </td>
                    <td className="max-w-0 truncate px-2 py-1.5" title={value.repr}>
                      {value.repr}
                    </td>
                    <td className="w-px px-2 py-1.5 text-right whitespace-nowrap text-muted-foreground">
                      {value.type}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}

      {explanation.learnMore && (
        <button
          type="button"
          className="text-left text-sm text-primary underline-offset-2 hover:underline"
          onClick={() =>
            void backend.openExternal(explanation.learnMore!.url).catch(() => undefined)
          }
        >
          Learn more: {explanation.learnMore.label} ↗
        </button>
      )}

      <details className="rounded-lg border bg-card px-3 py-2 text-sm">
        <summary className="cursor-pointer text-muted-foreground">
          Python's original message
        </summary>
        <p className="mt-2 font-mono text-xs break-words">
          {explanation.errorType}: {explanation.message}
        </p>
      </details>

      <Separator />
      {report && (
        // Keyed by the report so a new error starts with a fresh answer.
        <LocalTutor
          key={`${report.type}:${report.line}:${report.message}:${code.length}`}
          code={code}
          report={report}
          explanation={explanation}
          model={localModel}
          onModelChange={onLocalModelChange}
        />
      )}
    </article>
  );
}

function CodeSample({
  label,
  tone,
  code,
}: {
  label: string;
  tone: "wrong" | "right";
  code: string;
}) {
  return (
    <figure className="overflow-hidden rounded-lg border">
      <figcaption
        className={
          tone === "wrong"
            ? "bg-ctp-red/10 px-2 py-1 text-xs text-ctp-red"
            : "bg-ctp-green/10 px-2 py-1 text-xs text-ctp-green"
        }
      >
        {label}
      </figcaption>
      <pre className="overflow-x-auto bg-background px-2 py-1.5 font-mono text-xs leading-relaxed">
        {code}
      </pre>
    </figure>
  );
}

function LocalTutor({
  code,
  report,
  explanation,
  model,
  onModelChange,
}: {
  code: string;
  report: ErrorReport;
  explanation: Explanation;
  model: string;
  onModelChange: (model: string) => void;
}) {
  const [status, setStatus] = useState<LocalModelStatus | null>(null);
  const [answer, setAnswer] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);

  useEffect(() => {
    void backend.localModelStatus().then(setStatus);
  }, []);

  const refresh = () => {
    setStatus(null);
    void backend.localModelStatus().then(setStatus);
  };

  const selected = selectedTutorModel(model, status?.models ?? []);

  const ask = async () => {
    if (!selected || asking) return;
    setAsking(true);
    setProblem(null);
    try {
      setAnswer(
        await backend.localModelGenerate(selected, buildTutorPrompt(code, report, explanation)),
      );
    } catch (error) {
      setProblem(errorText(error));
    } finally {
      setAsking(false);
    }
  };

  return (
    <section className="space-y-2">
      <div className="flex items-center gap-2">
        <CpuIcon className="size-4 text-muted-foreground" />
        <h4 className="text-sm font-medium">Local tutor</h4>
        <Button
          variant="ghost"
          size="icon-xs"
          className="ml-auto"
          aria-label="Check for local models"
          onClick={refresh}
        >
          <RefreshCwIcon />
        </Button>
      </div>
      {status === null ? (
        <p className="text-xs text-muted-foreground">Looking for Ollama…</p>
      ) : !status.available || status.models.length === 0 ? (
        <p className="text-xs text-muted-foreground">
          Want a longer explanation? Install{" "}
          <button
            type="button"
            className="text-primary underline-offset-2 hover:underline"
            onClick={() => void backend.openExternal("https://ollama.com/download")}
          >
            Ollama
          </button>{" "}
          and download a small coding model. It runs on your computer, and your code never leaves
          it.
        </p>
      ) : (
        <div className="space-y-2">
          <div className="flex gap-2">
            <Select value={selected} onValueChange={onModelChange}>
              <SelectTrigger size="sm" className="min-w-0 flex-1" aria-label="Local model">
                <SelectValue placeholder="Choose a model" />
              </SelectTrigger>
              <SelectContent>
                {status.models.map((name) => (
                  <SelectItem key={name} value={name}>
                    {name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Button size="sm" onClick={() => void ask()} disabled={asking || !selected}>
              {asking ? <Loader2Icon className="animate-spin" /> : <SparklesIcon />} Ask
            </Button>
          </div>
          {problem && <p className="text-xs text-destructive">{problem}</p>}
          {answer && (
            <p className="rounded-lg border bg-card p-3 text-sm whitespace-pre-wrap">{answer}</p>
          )}
        </div>
      )}
    </section>
  );
}
