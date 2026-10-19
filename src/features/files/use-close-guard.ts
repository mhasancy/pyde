import { useCallback, useEffect, useRef, useState } from "react";
import { backend } from "@/lib/backend";
import { planClose, resolveClose, type UnsavedAnswer } from "./close-guard";
import type { PyDocument } from "./use-document";

export type { UnsavedAnswer } from "./close-guard";

interface CloseGuard {
  /** The files waiting for an answer, or null when nothing is being asked. */
  asking: readonly PyDocument[] | null;
  answer: (answer: UnsavedAnswer) => void;
}

/**
 * Asks about unsaved files before the window closes. The caller renders the prompt from `asking`
 * and reports the choice through `answer`. Nothing is lost on a mistake: "Cancel" keeps the
 * window open, and so does a cancelled "Save as" dialog.
 */
export function useCloseGuard({
  dirtyDocs,
  save,
  discard,
}: {
  dirtyDocs: readonly PyDocument[];
  save: (id: number) => Promise<string | null>;
  discard: (ids: readonly number[]) => void;
}): CloseGuard {
  const [asking, setAsking] = useState<readonly PyDocument[] | null>(null);
  const answerRef = useRef<((answer: UnsavedAnswer) => void) | null>(null);
  // Read through a ref so the listener is registered once and still sees the current props.
  const latest = useRef({ dirtyDocs, save, discard });
  useEffect(() => {
    latest.current = { dirtyDocs, save, discard };
  });

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let gone = false;
    void backend
      .onCloseRequested(async () => {
        const { dirtyDocs: dirty, save: saveOne, discard: discardChanges } = latest.current;
        const plan = planClose(dirty, answerRef.current !== null);
        if (plan.action === "allow") return true;
        if (plan.action === "block") return false;
        const answer = await new Promise<UnsavedAnswer>((resolve) => {
          answerRef.current = resolve;
          setAsking(plan.docs);
        });
        const results: (string | null)[] = [];
        if (answer === "save") {
          for (const doc of plan.docs) {
            const saved = await saveOne(doc.id);
            results.push(saved);
            if (saved === null) break;
          }
        }
        if (answer === "discard") discardChanges(plan.docs.map((doc) => doc.id));
        return resolveClose(answer, results);
      })
      .then((off) => (gone ? off() : (unlisten = off)));
    return () => {
      gone = true;
      unlisten?.();
    };
  }, []);

  const answer = useCallback((value: UnsavedAnswer) => {
    const resolve = answerRef.current;
    answerRef.current = null;
    setAsking(null);
    resolve?.(value);
  }, []);

  return { asking, answer };
}
