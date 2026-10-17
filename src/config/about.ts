/**
 * Shown in Help → About. Edit freely: this is the only place the author's
 * details live in the UI.
 */
export const APP = {
  name: "PyDE",
  tagline: "A fast, friendly Python IDE for beginners and students.",
  repository: "https://github.com/mhasancy/pyde",
  license: "MIT",
} as const;

export const AUTHOR = {
  name: "Md. Mahadi Hasan",
  role: "Front-End Developer",
  location: "Narayanganj, Bangladesh",
  github: "https://github.com/mhasancy",
  website: "https://mhasan.web.app/",
  /** Optional. Shown in About when set, e.g. "you@example.com". */
  email: "" as string,
} as const;

export const BUILT_WITH = [
  "Tauri",
  "React",
  "shadcn/ui",
  "CodeMirror",
  "Catppuccin",
  "Vite+",
] as const;
