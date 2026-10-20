import { python, pythonLanguage } from "@codemirror/lang-python";
import { LanguageSupport } from "@codemirror/language";
import { styleTags, tags } from "@lezer/highlight";

// The stock parser leaves parameters and type annotations as ordinary variables.
export const editorPython = new LanguageSupport(
  pythonLanguage.configure({
    props: [
      styleTags({
        // shortcut: bare default names share this tag; use semantic tokens if name resolution is added.
        "ParamList/VariableName": tags.local(tags.variableName),
        "TypeDef/VariableName": tags.typeName,
        "Decorator/VariableName": tags.annotation,
      }),
    ],
  }),
  python().support,
);
