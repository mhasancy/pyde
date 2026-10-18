import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

/** Merge Tailwind class names, letting later classes win over earlier ones. */
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

/** One line to say what went wrong, whatever shape the rejection has. */
export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
