# PyDE screenshots

## Consistent design implementation

October 20, 2026, Windows 11 development build with an isolated profile. These follow the v0.1.0
release and show app-owned UI with the Windows material configuration, not macOS Liquid Glass.
All captures came from the native app using demonstration code and the normal controls.

| File                                                                             | Shows                                                                                                             |
| -------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| [consistent-mac-dark.png](consistent-mac-dark.png)                               | Neutral dark workspace after both starter input prompts; captured before the final Windows chrome tint adjustment |
| [consistent-mac-settings-light.png](consistent-mac-settings-light.png)           | Compact grouped Settings in neutral light at 100%                                                                 |
| [consistent-mac-settings-200.png](consistent-mac-settings-200.png)               | Latte Settings at 200% in the normal-width window                                                                 |
| [consistent-mac-settings-narrow-200.png](consistent-mac-settings-narrow-200.png) | Final minimum-width Settings at 200%, all 15 accent choices wrapped and Done visible                              |
| [consistent-mac-error-light.png](consistent-mac-error-light.png)                 | Real division-by-zero output and explanation in neutral light                                                     |
| [consistent-mac-save-sheet.png](consistent-mac-save-sheet.png)                   | Shared unsaved-file sheet with Cancel focused                                                                     |
| [consistent-mac-package-confirm.png](consistent-mac-package-confirm.png)         | Nested package removal confirmation; cancelled without removing the package                                       |

Screenshots are endpoint evidence. They do not measure frame pacing, native Mac typography or trackpad physics.

## Current v0.1.0 captures

Captured on October 20, 2026 in an isolated Windows 11 PyDE development window, using real Python
execution and the normal app controls. These show Windows theme rendering, not native macOS materials.
The test profile is separate from the learner's saved files and settings.
The screenshots use the test machine's Python 3.14.6; release installers include Python 3.13.

| File                                   | Shows                                                            |
| -------------------------------------- | ---------------------------------------------------------------- |
| [desktop-latte.jpg](desktop-latte.jpg) | Welcome program, interactive input and completed output in Latte |
| [desktop-mocha.jpg](desktop-mocha.jpg) | The same completed program in Mocha                              |
| [latte-error.jpg](latte-error.jpg)     | A ValueError, highlighted source and Assistant help in Latte     |
| [mocha-error.jpg](mocha-error.jpg)     | The same error and help in Mocha                                 |

The README uses the error captures. Keep their program and panel arrangement comparable between
themes. Use only demonstration code and sample answers; exclude personal files and paths.

## Earlier design evidence

The four `.png` captures predate this release refresh and are retained as historical evidence.

`golden-gate-dark.jpg`, `golden-gate-mocha.jpg`, `golden-gate-settings-light.jpg` and
`golden-gate-save-sheet.jpg` record the earlier October 20 design pass. They remain linked from
[the Mac experience record](../MAC_EXPERIENCE.md) as historical evidence. They do not demonstrate
the later tab-history and runner fixes or real macOS window materials.
