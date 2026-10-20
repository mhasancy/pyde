import { useCallback, useEffect, useRef, useState } from "react";
import { backend } from "@/lib/backend";
import { planClose, resolveClose, type UnsavedAnswer } from "./close-guard";
import type { PyDocument } from "./use-document";

export type { UnsavedAnswer } from "./close-guard";

interface CloseGuard {
  /** The files waiting for an answer, or null when nothing is being asked. */
  asking: readonly PyDocument[] | null;
  answer: (answer: UnsavedAnswer) => void;
  ask: (docs: readonly PyDocument[]) => Promise<UnsavedAnswer>;
}

/**
 * Asks about unsaved files before the window closes. The caller renders the prompt from `asking`
 * and reports the choice through `answer`. Nothing is lost on a mistake: "Cancel" keeps the
 * window open, and so does a cancelled "Save as" dialog.
 */
export function useCloseGuard({
  docs,
  save,
  discard,
}: {
  docs: readonly PyDocument[];
  save: (id: number) => Promise<string | null>;
  discard: (ids: readonly number[]) => void;
}): CloseGuard {
  const [asking, setAsking] = useState<readonly PyDocument[] | null>(null);
  const answerRef = useRef<((answer: UnsavedAnswer) => void) | null>(null);
  // Read through a ref so the listener is registered once and still sees the current props.
  const latest = useRef({ docs, save, discard });
  useEffect(() => {
    latest.current = { docs, save, discard };
  });

  const ask = useCallback((docs: readonly PyDocument[]) => {
    const plan = planClose(docs, answerRef.current !== null);
    if (plan.action === "allow") return Promise.resolve<UnsavedAnswer>("discard");
    if (plan.action === "block") return Promise.resolve<UnsavedAnswer>("cancel");
    return new Promise<UnsavedAnswer>((resolve) => {
      answerRef.current = resolve;
      setAsking(plan.docs);
    });
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let gone = false;
    void backend
      .onCloseRequested(async () => {
        const { docs: before, save: saveOne, discard: discardChanges } = latest.current;
        const dirty = before.filter((doc) => doc.text !== doc.savedText);
        if (dirty.length === 0) return true;
        const answer = await ask(dirty);
        const results: (string | null)[] = [];
        if (answer === "save") {
          for (const doc of dirty) {
            const saved = await saveOne(doc.id);
            results.push(saved);
            if (saved === null) break;
          }
        }
        if (!resolveClose(answer, results)) return false;
        // A slow save must not approve losing edits made after the question was shown.
        if (
          latest.current.docs.some((doc) => {
            const original = before.find((candidate) => candidate.id === doc.id);
            return original ? doc.text !== original.text : doc.text !== doc.savedText;
          })
        )
          return false;
        if (answer === "discard") discardChanges(dirty.map((doc) => doc.id));
        return true;
      })
      .then((off) => (gone ? off() : (unlisten = off)));
    return () => {
      gone = true;
      unlisten?.();
    };
  }, [ask]);

  const answer = useCallback((value: UnsavedAnswer) => {
    const resolve = answerRef.current;
    answerRef.current = null;
    setAsking(null);
    resolve?.(value);
  }, []);

  return { asking, answer, ask };
}
