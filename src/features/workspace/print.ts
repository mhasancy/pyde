function escapeHtml(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

/** Print the source like a beginner expects: the open file's text on paper. */
export function printSource(name: string, text: string) {
  const frame = document.createElement("iframe");
  // Styled this way so the frame never disturbs the layout, but still prints.
  frame.className = "pointer-events-none fixed size-0 border-0";
  frame.title = `Print ${name}`;
  frame.srcdoc = `<!doctype html><html><head><title>${escapeHtml(name)}</title><style>
body { font-family: "JetBrains Mono", monospace; font-size: 12px; margin: 4rem 5rem; }
pre { white-space: pre-wrap; word-break: break-all; margin: 0; }
</style></head><body><pre>${escapeHtml(text)}</pre></body></html>`;
  frame.onload = () => {
    const tidy = () => window.setTimeout(() => frame.remove(), 1000);
    frame.contentWindow?.addEventListener("afterprint", tidy);
    // The print sheet blocks the page, so let the File menu finish closing first.
    window.setTimeout(() => frame.contentWindow?.print(), 150);
  };
  document.body.appendChild(frame);
}
