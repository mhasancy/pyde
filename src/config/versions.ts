/** Shown in Help → Version History. Newest first; keep wording plain for beginners. */
export const VERSIONS: readonly {
  version: string;
  date: string;
  summary?: string;
  sections: readonly { title: string; items: readonly string[] }[];
}[] = [
  {
    version: "0.3.3",
    date: "2026-10-23",
    sections: [
      {
        title: "Improved",
        items: [
          "Dialogs are centred with rounded corners again, including Save your changes? and Go to Line.",
          "When you press Tab to move between buttons, the selected button gets an accent border and keeps its colors.",
          "Print… no longer leaves the File menu open.",
        ],
      },
    ],
  },
  {
    version: "0.3.2",
    date: "2026-10-23",
    sections: [
      {
        title: "Improved",
        items: [
          "Variable names use a lighter weight so they no longer look too heavy.",
          "The Save your changes? window is tidier, with the buttons right under the message.",
        ],
      },
    ],
  },
  {
    version: "0.3.1",
    date: "2026-10-23",
    sections: [
      {
        title: "Improved",
        items: [
          "Variable names are semibold, and comments are lighter so the code stands out.",
          "In strings, only the quote marks are bold, not the text inside.",
        ],
      },
    ],
  },
  {
    version: "0.3.0",
    date: "2026-10-23",
    sections: [
      {
        title: "New",
        items: [
          "Help → Send Feedback sends a message to the author by email or WhatsApp. No account needed.",
          "Help → Version History shows what changed in each release.",
          "View → Output on the Right, Views at the Bottom swaps the two panels.",
        ],
      },
      {
        title: "Improved",
        items: [
          "Light themes use darker, more vivid code colors. print, values and operators are bold.",
          "A run stops when you switch files or close its tab, and closing it clears Output and Shell.",
          "==, <= and >= now look exactly as you type them.",
          "The empty editor no longer shows your desktop behind it.",
        ],
      },
    ],
  },
  {
    version: "0.2.0",
    date: "2026-10-20",
    sections: [
      {
        title: "New",
        items: [
          "Help → Check for Updates, plus a quiet check at startup. Updates install and restart for you.",
          "Smoother motion: panels slide in and out and dialogs ease open.",
          "A new About dialog with contact buttons.",
          "A welcome screen with New file and Open file when no files are open.",
        ],
      },
      {
        title: "Changed",
        items: [
          "The theme menu shows only the active palette and works with the arrow keys.",
          "Editor colors follow the Catppuccin guide more closely.",
        ],
      },
    ],
  },
  {
    version: "0.1.0",
    date: "2026-10-20",
    summary: "First early release for Windows, macOS and Linux. Python 3.13 is included.",
    sections: [
      {
        title: "New",
        items: [
          "Python editor with file tabs, completion, live checks, search, recent files and session recovery.",
          "Run with inline input, a separate Python Shell, Stop, and Run in terminal.",
          "Plain-English help for more than 55 common mistakes, with the error line highlighted.",
          "Step debugger, trace, and views for variables, stack frames, notes and plots.",
          "Package management, interpreter selection and an optional local tutor.",
          "Light, dark and system appearance, several palettes, and interface scaling.",
        ],
      },
      {
        title: "Good to know",
        items: [
          "Installers are not signed, so Windows or macOS may warn you when you open them.",
          "Programs you run have the same permissions as you and are not sandboxed.",
        ],
      },
    ],
  },
];
