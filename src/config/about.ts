/**
 * Shown in Help → About. Edit freely: this is the only place the author's
 * details live in the UI.
 */
export const APP = {
  name: "PyDE",
  tagline: "A fast, friendly Python IDE for beginners and students.",
  repository: "https://github.com/mhasancy/pyde",
  license: "MIT",
  copyrightYear: 2026,
} as const;

export const AUTHOR = {
  name: "Md. Mahadi Hasan",
  location: "Narayanganj, Bangladesh",
  github: "https://github.com/mhasancy",
  website: "https://mahadi.net/",
  /** Optional. Shown in About when set, e.g. "you@example.com". */
  email: "" as string,
} as const;
