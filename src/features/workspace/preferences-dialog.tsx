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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

import { useTheme } from "@/features/theme/theme-context";
import {
  ACCENTS,
  isDark,
  DARK_FLAVORS,
  DEFAULT_THEME,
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
      <DialogContent className="flex h-[38rem] flex-col gap-0 overflow-hidden p-0 sm:max-w-3xl">
        <DialogHeader className="shrink-0 border-b px-5 py-4 pr-12">
          <DialogTitle>Settings</DialogTitle>
          <DialogDescription>Choose how PyDE looks and runs your programs.</DialogDescription>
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
  const { theme, choice, setChoice } = useTheme();
  const [models, setModels] = useState<LocalModelStatus | null>(null);
  const [path, setPath] = useState(settings.pythonPath);
  const [pathCheck, setPathCheck] = useState<string | null>(null);
  const macAppearance =
    choice.light === DEFAULT_THEME.light &&
    choice.dark === DEFAULT_THEME.dark &&
    choice.accent === DEFAULT_THEME.accent;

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
    <div className="preferences-shell flex min-h-0 flex-1 flex-col">
      <Tabs
        defaultValue="look"
        orientation="vertical"
        className="settings-layout min-h-0 flex-1 gap-0"
      >
        <TabsList className="settings-tabs app-chrome" aria-label="Settings sections">
          <TabsTrigger value="look" aria-label="Appearance" title="Appearance">
            <PaletteIcon aria-hidden />
            <span>Appearance</span>
          </TabsTrigger>
          <TabsTrigger value="editor" aria-label="Editor" title="Editor">
            <CodeXmlIcon aria-hidden />
            <span>Editor</span>
          </TabsTrigger>
          <TabsTrigger value="python" aria-label="Python" title="Python">
            <TerminalIcon aria-hidden />
            <span>Python</span>
          </TabsTrigger>
          <TabsTrigger value="tutor" aria-label="Tutor" title="Tutor">
            <GraduationCapIcon aria-hidden />
            <span>Tutor</span>
          </TabsTrigger>
        </TabsList>

        <div className="settings-content min-w-0 flex-1 overflow-y-auto bg-background p-5">
          <TabsContent value="look" className="space-y-5">
            <h2 className="text-base font-semibold">Appearance</h2>
            <div className="settings-group">
              <Field label="macOS appearance" description="Neutral colors with a blue accent.">
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={macAppearance}
                  onClick={() => setChoice({ ...DEFAULT_THEME, mode: choice.mode })}
                >
                  {macAppearance ? "Applied" : "Apply"}
                </Button>
              </Field>
            </div>
            <div className="settings-group">
              <Field label="Mode">
                <Choices
                  options={MODES.map((mode) => ({
                    value: mode,
                    label: mode === "system" ? "System" : MODE_LABELS[mode],
                  }))}
                  value={choice.mode}
                  onPick={(mode) => setChoice({ ...choice, mode })}
                />
              </Field>
              <Field label="Interface size">
                <Selection
                  label="Interface size"
                  options={UI_SCALES.map((scale) => ({
                    value: scale as number,
                    label: `${scale}%`,
                  }))}
                  value={settings.uiScale}
                  onPick={(uiScale) => onChange({ uiScale })}
                />
              </Field>
              {/* Only the palette on screen; System follows the OS. */}
              {(
                [
                  ["light", "Light theme", LIGHT_FLAVORS],
                  ["dark", "Dark theme", DARK_FLAVORS],
                ] as const
              )
                .filter(([key]) => key === (isDark(theme.flavor) ? "dark" : "light"))
                .map(([key, label, list]) => (
                  <Field key={key} label={label}>
                    <Selection
                      label={label}
                      options={list.map((flavor) => ({
                        value: flavor,
                        label: flavorLabel(flavor),
                        swatch: colorHex(flavor, "base"),
                      }))}
                      value={choice[key]}
                      onPick={(flavor) => setChoice({ ...choice, [key]: flavor })}
                    />
                  </Field>
                ))}
              <Field label="Accent color" description={accentLabel(theme.accent)}>
                <div className="accent-choices">
                  {ACCENTS.map((accent) => (
                    <button
                      key={accent}
                      type="button"
                      aria-label={`${accentLabel(accent)} accent`}
                      aria-pressed={choice.accent === accent}
                      title={accentLabel(accent)}
                      onClick={() => setChoice({ ...choice, accent })}
                      className="flex size-9 items-center justify-center rounded-lg outline-none hover:bg-accent focus-visible:bg-accent"
                    >
                      <span
                        className={cn(
                          "flex size-7 items-center justify-center rounded-full",
                          choice.accent === accent &&
                            "ring-2 ring-foreground/60 ring-offset-2 ring-offset-popover",
                        )}
                        style={{ background: `var(--ctp-${accent})` }}
                      >
                        {choice.accent === accent && (
                          <CheckIcon aria-hidden className="size-3.5 text-primary-foreground" />
                        )}
                      </span>
                    </button>
                  ))}
                </div>
              </Field>
            </div>
            <p className="text-xs text-muted-foreground">
              System mode follows this computer’s light or dark setting.
            </p>
          </TabsContent>

          <TabsContent value="editor" className="space-y-5">
            <h2 className="text-base font-semibold">Editor</h2>
            <div className="settings-group">
              <Field label="Text size" description="Used in the editor, Output and Shell.">
                <div className="flex items-center gap-3">
                  <Button
                    size="sm"
                    variant="secondary"
                    disabled={settings.fontSize <= FONT_SIZES.min}
                    aria-label="Smaller text"
                    onClick={() => onChange({ fontSize: settings.fontSize - 1 })}
                  >
                    −
                  </Button>
                  <span className="w-12 text-center tabular-nums">{settings.fontSize}px</span>
                  <Button
                    size="sm"
                    variant="secondary"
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
                  options={TAB_SIZES.map((size) => ({
                    value: size as number,
                    label: String(size),
                  }))}
                  value={settings.tabSize}
                  onPick={(tabSize) => onChange({ tabSize })}
                />
              </Field>
              <label className="flex items-center gap-3 p-3 text-sm" htmlFor="live-check">
                <Checkbox.Root
                  id="live-check"
                  checked={settings.liveCheck}
                  onCheckedChange={(checked) => onChange({ liveCheck: checked === true })}
                  className="flex size-4 shrink-0 items-center justify-center rounded-[5px] border border-control-border bg-control text-primary-foreground shadow-(--shadow-control) outline-none focus-visible:bg-accent focus-visible:text-accent-foreground data-[state=checked]:border-primary data-[state=checked]:bg-primary"
                >
                  <Checkbox.Indicator>
                    <CheckIcon aria-hidden className="size-3" />
                  </Checkbox.Indicator>
                </Checkbox.Root>
                Underline mistakes while I type
              </label>
            </div>
          </TabsContent>

          <TabsContent value="python" className="space-y-5">
            <h2 className="text-base font-semibold">Python</h2>
            <div className="settings-group space-y-3 p-3">
              <label className="block text-sm font-medium" htmlFor="settings-python-path">
                Path to Python
              </label>
              <p className="text-xs text-muted-foreground" id="python-path-help">
                Leave empty to let PyDE find Python. Choose Test and save to apply this change.
              </p>
              <div className="flex flex-wrap justify-end gap-2">
                <Input
                  id="settings-python-path"
                  aria-describedby="python-path-help"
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
            </div>
          </TabsContent>

          <TabsContent value="tutor" className="space-y-5">
            <h2 className="text-base font-semibold">Tutor</h2>
            <p className="text-sm text-muted-foreground">
              The tutor runs on this computer with Ollama. Your code never leaves the computer.
            </p>
            {models === null ? (
              <p className="text-sm">Looking for local models…</p>
            ) : !models.available || models.models.length === 0 ? (
              <p className="text-sm">
                No local models found. Install Ollama and download a model, then open Settings
                again.
              </p>
            ) : (
              <div className="settings-group">
                <Field label="Local model">
                  <Selection
                    label="Local model"
                    options={[
                      { value: "", label: "Off" },
                      ...models.models.map((name) => ({ value: name, label: name })),
                    ]}
                    value={settings.localModel}
                    onPick={(localModel) => onChange({ localModel })}
                  />
                </Field>
              </div>
            )}
          </TabsContent>
        </div>
      </Tabs>

      <div className="app-chrome flex shrink-0 items-center justify-end gap-3 border-t px-4 py-3">
        <span className="mr-auto text-xs text-muted-foreground">
          Settings save automatically. For Python, use Test and save.
        </span>
        <Button className="min-w-20" onClick={onClose}>
          Done
        </Button>
      </div>
    </div>
  );
}

function Field({
  label,
  description,
  children,
}: {
  label: string;
  description?: string;
  children: ReactNode;
}) {
  return (
    <div className="settings-row" role="group" aria-label={label}>
      <div className="min-w-0">
        <div className="text-sm font-medium">{label}</div>
        {description && <p className="mt-1 text-xs text-muted-foreground">{description}</p>}
      </div>
      <div className="min-w-0 max-w-full">{children}</div>
    </div>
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
      className="inline-flex max-w-full flex-wrap gap-0.5 rounded-lg bg-foreground/5 p-[3px]"
      role="group"
    >
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={value === option.value}
          onClick={() => onPick(option.value)}
          className={cn(
            "flex min-h-6 flex-1 items-center justify-center gap-1.5 rounded-md px-2.5 py-0.5 text-sm outline-none transition-colors focus-visible:bg-accent focus-visible:text-accent-foreground",
            value === option.value
              ? "bg-control text-foreground shadow-(--shadow-control)"
              : "text-muted-foreground hover:bg-accent hover:text-foreground",
          )}
        >
          {option.swatch && (
            <span
              aria-hidden
              className="size-3.5 rounded-full border border-foreground/25"
              style={{ background: option.swatch }}
            />
          )}
          {option.label}
        </button>
      ))}
    </div>
  );
}

function Selection<T extends string | number>({
  label,
  options,
  value,
  onPick,
}: {
  label: string;
  options: { value: T; label: string; swatch?: string }[];
  value: T;
  onPick: (value: T) => void;
}) {
  return (
    <Select
      value={String(options.findIndex((option) => option.value === value))}
      onValueChange={(index) => {
        const option = options[Number(index)];
        if (option) onPick(option.value);
      }}
    >
      <SelectTrigger size="sm" aria-label={label} className="w-28 min-w-0 max-w-full">
        <SelectValue />
      </SelectTrigger>
      <SelectContent className="p-1.5">
        {options.map((option, index) => (
          <SelectItem key={option.value} value={String(index)}>
            {option.swatch && (
              <span
                aria-hidden
                className="inline-block size-3.5 rounded-full border border-foreground/25"
                style={{ background: option.swatch }}
              />
            )}
            {option.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
