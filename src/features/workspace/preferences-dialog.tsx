import { CheckIcon, CodeXmlIcon, GraduationCapIcon, PaletteIcon, TerminalIcon } from "lucide-react";
import { Checkbox } from "radix-ui";
import { useEffect, useState, type ReactNode } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

import { useTheme } from "@/features/theme/theme-context";
import {
  ACCENTS,
  DARK_FLAVORS,
  LIGHT_FLAVORS,
  MODES,
  MODE_LABELS,
  accentLabel,
  colorHex,
  flavorLabel,
} from "@/features/theme/themes";
import { backend, type LocalModelStatus } from "@/lib/backend";
import { FONT_SIZES, TAB_SIZES, UI_SCALES, type Settings } from "@/lib/settings";
import { cn } from "@/lib/utils";

interface PreferencesProps {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
  detectedPython: string | null;
}

export function PreferencesDialog({
  open,
  onOpenChange,
  ...props
}: PreferencesProps & { open: boolean; onOpenChange: (open: boolean) => void }) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Settings</DialogTitle>
          <DialogDescription>
            Changes take effect right away and stay for next time.
          </DialogDescription>
        </DialogHeader>
        <PreferencesContent {...props} onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

export function PreferencesContent({
  settings,
  onChange,
  detectedPython,
  onClose,
}: PreferencesProps & { onClose: () => void }) {
  const { choice, setChoice } = useTheme();
  const [models, setModels] = useState<LocalModelStatus | null>(null);
  const [path, setPath] = useState(settings.pythonPath);
  const [pathCheck, setPathCheck] = useState<string | null>(null);

  useEffect(() => {
    void backend
      .localModelStatus()
      .then(setModels, () =>
        setModels({ available: false, models: [], error: "Local models could not be checked." }),
      );
  }, []);

  const testPath = () => {
    if (!path.trim()) {
      onChange({ pythonPath: "" });
      setPathCheck("PyDE will find a Python by itself.");
      return;
    }
    void backend.detectPython(path).then(
      (info) => {
        onChange({ pythonPath: path.trim() });
        setPathCheck(`Works: Python ${info.version}. Saved.`);
      },
      () => setPathCheck("This path did not work. Check the folder and file name."),
    );
  };

  return (
    <>
      <Tabs defaultValue="look">
        <TabsList className="settings-tabs" aria-label="Settings sections">
          <TabsTrigger value="look">
            <PaletteIcon aria-hidden />
            Look
          </TabsTrigger>
          <TabsTrigger value="editor">
            <CodeXmlIcon aria-hidden />
            Editor
          </TabsTrigger>
          <TabsTrigger value="python">
            <TerminalIcon aria-hidden />
            Python
          </TabsTrigger>
          <TabsTrigger value="tutor">
            <GraduationCapIcon aria-hidden />
            Tutor
          </TabsTrigger>
        </TabsList>

        <TabsContent value="look" className="space-y-4 pt-2">
          <Field label="Interface size">
            <Choices
              options={UI_SCALES.map((scale) => ({ value: scale as number, label: `${scale}%` }))}
              value={settings.uiScale}
              onPick={(uiScale) => onChange({ uiScale })}
            />
          </Field>
          <Field label="Mode">
            <Choices
              options={MODES.map((mode) => ({ value: mode, label: MODE_LABELS[mode] }))}
              value={choice.mode}
              onPick={(mode) => setChoice({ ...choice, mode })}
            />
          </Field>
          <Field label="Light colors">
            <Choices
              options={LIGHT_FLAVORS.map((flavor) => ({
                value: flavor,
                label: flavorLabel(flavor),
                swatch: colorHex(flavor, "base"),
              }))}
              value={choice.light}
              onPick={(light) => setChoice({ ...choice, light })}
            />
          </Field>
          <Field label="Dark colors">
            <Choices
              options={DARK_FLAVORS.map((flavor) => ({
                value: flavor,
                label: flavorLabel(flavor),
                swatch: colorHex(flavor, "base"),
              }))}
              value={choice.dark}
              onPick={(dark) => setChoice({ ...choice, dark })}
            />
          </Field>
          <Field label="Accent color">
            <div className="flex flex-wrap gap-1.5">
              {ACCENTS.map((accent) => (
                <button
                  key={accent}
                  type="button"
                  aria-label={`${accentLabel(accent)} accent`}
                  aria-pressed={choice.accent === accent}
                  title={accentLabel(accent)}
                  onClick={() => setChoice({ ...choice, accent })}
                  className={cn(
                    "flex size-6 items-center justify-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring",
                    choice.accent === accent &&
                      "ring-2 ring-foreground/60 ring-offset-2 ring-offset-popover",
                  )}
                  style={{ background: `var(--ctp-${accent})` }}
                >
                  {choice.accent === accent && (
                    <CheckIcon aria-hidden className="size-3.5 text-primary-foreground" />
                  )}
                </button>
              ))}
            </div>
          </Field>
        </TabsContent>

        <TabsContent value="editor" className="space-y-4 pt-2">
          <Field label="Text size">
            <div className="flex items-center gap-3">
              <Button
                size="sm"
                variant="ghost"
                disabled={settings.fontSize <= FONT_SIZES.min}
                aria-label="Smaller text"
                onClick={() => onChange({ fontSize: settings.fontSize - 1 })}
              >
                −
              </Button>
              <span className="w-12 text-center tabular-nums">{settings.fontSize}px</span>
              <Button
                size="sm"
                variant="ghost"
                disabled={settings.fontSize >= FONT_SIZES.max}
                aria-label="Bigger text"
                onClick={() => onChange({ fontSize: settings.fontSize + 1 })}
              >
                +
              </Button>
            </div>
          </Field>
          <Field label="Spaces per indent (Tab key)">
            <Choices
              options={TAB_SIZES.map((size) => ({ value: size as number, label: String(size) }))}
              value={settings.tabSize}
              onPick={(tabSize) => onChange({ tabSize })}
            />
          </Field>
          <label className="flex items-center gap-2 text-sm" htmlFor="live-check">
            <Checkbox.Root
              id="live-check"
              checked={settings.liveCheck}
              onCheckedChange={(checked) => onChange({ liveCheck: checked === true })}
              className="flex size-4 shrink-0 items-center justify-center rounded-[5px] border border-control-border bg-control text-primary-foreground shadow-(--shadow-control) outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background data-[state=checked]:border-primary data-[state=checked]:bg-primary"
            >
              <Checkbox.Indicator>
                <CheckIcon aria-hidden className="size-3" />
              </Checkbox.Indicator>
            </Checkbox.Root>
            Underline mistakes while I type
          </label>
        </TabsContent>

        <TabsContent value="python" className="space-y-2 pt-2">
          <label className="text-sm" htmlFor="settings-python-path">
            Path to Python (leave empty to let PyDE find one)
          </label>
          <div className="flex gap-2">
            <Input
              id="settings-python-path"
              value={path}
              onChange={(event) => setPath(event.target.value)}
              spellCheck={false}
            />
            <Button variant="secondary" onClick={testPath}>
              Test and save
            </Button>
          </div>
          <p className="text-sm text-muted-foreground" role="status">
            {pathCheck ?? (detectedPython ? `Using Python ${detectedPython} right now.` : null)}
          </p>
        </TabsContent>

        <TabsContent value="tutor" className="space-y-2 pt-2">
          <p className="text-sm text-muted-foreground">
            The tutor runs on this computer with Ollama. Your code never leaves the computer.
          </p>
          {models === null ? (
            <p className="text-sm">Looking for local models…</p>
          ) : !models.available || models.models.length === 0 ? (
            <p className="text-sm">
              No local models found. Install Ollama and download a model, then open Settings again.
            </p>
          ) : (
            <Choices
              options={[
                { value: "", label: "Off" },
                ...models.models.map((name) => ({ value: name, label: name })),
              ]}
              value={settings.localModel}
              onPick={(localModel) => onChange({ localModel })}
            />
          )}
        </TabsContent>
      </Tabs>

      <div className="flex justify-end">
        <Button variant="secondary" onClick={onClose}>
          Done
        </Button>
      </div>
    </>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <fieldset className="min-w-0">
      <legend className="mb-2 text-sm font-medium">{label}</legend>
      {children}
    </fieldset>
  );
}

function Choices<T extends string | number>({
  options,
  value,
  onPick,
}: {
  options: { value: T; label: string; swatch?: string }[];
  value: T;
  onPick: (value: T) => void;
}) {
  return (
    <div
      className="inline-flex max-w-full flex-wrap gap-0.5 rounded-2xl bg-foreground/5 p-1"
      role="group"
    >
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={value === option.value}
          onClick={() => onPick(option.value)}
          className={cn(
            "flex min-h-7 items-center gap-1.5 rounded-full px-3 py-1 text-sm outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring",
            value === option.value
              ? "bg-control text-foreground shadow-(--shadow-control)"
              : "text-muted-foreground hover:bg-accent hover:text-foreground",
          )}
        >
          {option.swatch && (
            <span
              aria-hidden
              className="size-3 rounded-full border border-border"
              style={{ background: option.swatch }}
            />
          )}
          {option.label}
          {value === option.value && <CheckIcon className="size-3.5" />}
        </button>
      ))}
    </div>
  );
}
