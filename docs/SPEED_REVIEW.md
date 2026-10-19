# PyDE speed and beginner workflow review

Date: October 20, 2026. Baseline source: `d352497` on `agents/golden-gate-design`. The fixes below were
merged in [PR #10](https://github.com/mhasancy/pyde/pull/10) and are included in v0.1.0. See the
[release notes](releases/v0.1.0.md) for packaging and remaining platform limits.

## Baseline verdict

PyDE started a small saved program sooner than Thonny in this Windows comparison. It used substantially more private memory. The results support a faster warm Run for this workload. They do not establish faster application startup, faster Python execution, or superiority over every editor.

The basic Run, input, error explanation, and Stop workflows worked in the release window. Three beginner workflow problems were also reproduced: an idle Shell hides Run, switching files loses undo history, and a debugging error leaves its explanation hidden. Beginner ease remains untested: no learner trials have been conducted.

## Measured comparison

| Metric                                        | PyDE          | Thonny         |
| --------------------------------------------- | ------------- | -------------- |
| Warm Run request to program timestamp, median | 104.0 ms      | 225.1 ms       |
| Warm Run request to program timestamp, p95    | 125.2 ms      | 258.0 ms       |
| Warm Run sample range                         | 74.3–127.2 ms | 211.8–260.2 ms |
| Idle process-family private memory, median    | 229.09 MiB    | 72.11 MiB      |
| Idle process-family working-set sum, median   | 503.39 MiB    | 115.15 MiB     |
| Processes in the measured family              | 9             | 4              |

The median measured Run delay was about 54% shorter in PyDE. Private memory was about 3.2 times Thonny's. Private memory means committed memory belonging to these processes; it is not a measurement of physical RAM alone. Working-set sums can count shared pages repeatedly.

The machine had an Intel Core i5-12400, Windows 11 Pro 10.0.26300 x64, and 31.7 GiB of visible memory. PyDE 0.1.0 was built in release mode. [Thonny 5.0.0](https://pypi.org/project/thonny/5.0.0/) was installed from PyPI into an isolated environment. Both ran learner programs with the same base CPython 3.14.6 interpreter.

Both apps opened six matching saved test files. PyDE also retained its unchanged starter tab. Their default panels and different window sizes were retained. Each app used its own test settings and data directory.

### Timing method and limits

One warm-up Run per app was excluded. Twenty measured Runs per app followed, with the order balanced between apps. The clock started immediately before sending F5. The test program wrote `time.time_ns()` to a local witness file near the beginning of execution, after importing its standard-library helpers. Each new witness was checked against the request time. The samples were checked for the expected count and valid positive durations.

This metric includes automation overhead, key delivery, app handling, runner preparation, and the initial imports. It excludes output painting. It is not a click-to-visible-output or Python calculation-speed benchmark. The median is the middle result; p95 uses the nineteenth result out of twenty sorted samples.

Memory was sampled three times after the timing trials, including descendants of each app's launch process. Python and WebView processes were included. The samples describe these particular idle sessions, not peak memory or a guarantee for other machines.

The saved programs were:

- `benchmark.py`: write a timestamp witness and print `BENCH_READY`.
- `smoke.py`: ask for a name and print a greeting.
- `loop.py`: continuously print `working`.
- `error.py`: run `print(1 / 0)`.
- `tab-a.py` and `tab-b.py`: print their names.

Raw timings, memory summaries, versions, and limitations are in [speed-review-2026-10-20.json](speed-review-2026-10-20.json). The isolated environment and original witness program are retained under the ignored `.pyde-final-review.local/` directory.

## Baseline findings and resource gap

1. **High: output queue memory is unbounded.** `src-tauri/src/runner.rs:255` creates an unbounded channel. Readers enqueue before the 4 MB limit is enforced by the forwarder. Slow output delivery can therefore accumulate more than the advertised limit. An isolated review reproduction queued 64 MiB while the sink was held. Bound the queue and continue draining pipes after the output allowance is exhausted. The live print-loop check reached the cutoff and stopped successfully; it did not simulate a stalled sink.

2. **Medium: variable previews can hold a finished program open.** `python/pyde_runner.py:939` calls learner-defined `__repr__` through `reprlib`. Every ordinary Run requests globals in `src-tauri/src/runner.rs:195`. A local reproduction with a 100 ms method delayed the snapshot by 100.3 ms; a method that never returns can keep the program busy. Use bounded previews for exact built-in types and placeholders for arbitrary objects. Avoid whole-container copies or sorting merely to display a few values.

3. **Medium: switching files discards undo history.** `src/features/editor/code-editor.tsx:153` creates a new editor state for each file switch. In the release app, adding a comment in `tab-a.py`, visiting `tab-b.py`, returning, and pressing Undo left the comment unchanged. The caret also returned to the beginning. Preserve the state of each open tab.

4. **Medium: an idle Shell hides the script's Run button.** `src/App.tsx:432` chooses the toolbar state from the selected Output or Shell process. Opening an idle `>>>` prompt replaced Run with Stop. Keep script Run and Stop available independently, with clearly labelled Shell controls.

5. **Medium: the trace limit stops recording but not tracing.** `python/pyde_runner.py:715` returns `None` from an existing local trace callback after 500 records. A review reproduction still received 40,003 learner callbacks for a 20,000-iteration loop. Explicitly disable tracing at the limit and test that callbacks stop.

6. **Medium: debugging errors leave beginner help hidden.** `src/App.tsx:66` opens Variables on a debug pause. A normal division-by-zero Run displayed its explanation. Debugging the same file and continuing to the crash left Variables selected while Output showed the traceback. Reveal the Assistant on an error report or offer a clear explanation action in Output.

7. **Measured resource gap: PyDE uses more private memory in this workload.** The process-family median was 229.09 MiB versus 72.11 MiB. Set a memory budget for the intended student hardware and profile the full process family before choosing optimizations. The smaller JavaScript download size alone cannot establish a smaller desktop memory footprint.

## Baseline verification

| Check                                    | Result                                                      |
| ---------------------------------------- | ----------------------------------------------------------- |
| Frontend formatting, lint, and types     | Passed                                                      |
| Frontend tests                           | 181 passed                                                  |
| Production UI build                      | Passed; approximately 369.45 KB gzipped JavaScript          |
| Full Python runner suite                 | 63 passed, including both debugger implementations          |
| Rust formatting                          | Passed                                                      |
| Clippy, all targets with warnings denied | Passed                                                      |
| Rust tests                               | 52 passed                                                   |
| Isolated Windows release build           | Passed                                                      |
| Starter Run and input                    | Accepted `Ada` and `12`; printed `Next year you will be 13` |
| Ordinary error explanation               | Division-by-zero explanation and highlighted line displayed |
| Shell loop Stop                          | Endless loop terminated; Restart shell became available     |
| Continuous-output Stop                   | Reached the 4 MB message; Stop terminated the process       |
| Idle Shell / Run interaction             | Reported problem reproduced                                 |
| Undo after changing tabs                 | Reported problem reproduced                                 |
| Error help after debugging               | Reported problem reproduced                                 |

The full Python and Rust process tests required access outside the restricted execution sandbox. No app source code was changed during the baseline review.

## Remaining evidence needed

- Measure cold and warm application startup, Run to visibly painted output, typing under load, and numeric Stop latency.
- Repeat performance measurements on a modest student laptop and other supported operating systems.
- Test real beginners performing the same tasks in both apps. Record completion, time, mistakes, and requests for help. The current developer walkthrough cannot establish that learners find PyDE easier.

Fix the verified recovery and control problems first. Then reduce measured resource costs and repeat the comparisons. A defensible product goal is quicker, reliable completion of common beginner tasks on the hardware students actually use.

## Fix validation and resource budget

The six code findings are fixed on `agents/speed-review-fixes`; the baseline above is retained for comparison. Independent correctness, performance/reliability, testing, and beginner UX re-reviews found edge cases in class names, static attribute hints, trace unwinding, discarded tabs, and highlight scrolling. Those cases now have fixes and regressions.

- Output readers reserve their shared allowance before queueing, preserve UTF-8 boundaries and marker ordering, and drain even while forwarding is stalled. A 16 MiB test pipe reaches EOF with no consumer while only 4 MiB of text plus one marker is queued.
- Previews use bounded portions of exact builtins, never custom representation/iteration/length methods. Type names and attribute hints avoid dynamic hooks. Unknown objects and container subclasses show a type placeholder. Standard Python traceback formatting still has normal Python behavior, including its own exception formatting and spelling suggestions; learner programs remain ordinary unsandboxed processes.
- Tracing disables callbacks at 500 records, including recursive return events, and is cleared after shorter runs.
- Tabs retain undo, selection, scroll, and current settings. Closing and discarding work invalidate old editor states. Script controls stay independent of Shell, and a crash reveals Assistant after debugging.
- The new UI output limit retains at most 2,000 line breaks as well as 400,000 characters, with a plain notice about hidden older output. This addresses the additional memory problem found during stress validation.

Verification: 189 frontend tests, 71 Python tests, and 54 Rust tests passed; formatting, lint, types, production build, and Clippy passed. Windows development checks covered Run/input, tab-switch undo, separate script/Shell controls, loop Stop, and error help after debugging. Latte and Mocha were visually checked. Native macOS reopen and beginner trials still require their own validation.

For this Windows reference workload (release build, six small saved files plus the starter, one window, Shell stopped, prewarmed Run), the operating budget is **256 MiB median process-family private memory** across three idle samples. The continuous-output recovery budget is **384 MiB** after reaching the 4 MiB output limit and stopping. These are development targets for a 4 GiB student PC, not measurements from that class of hardware. Keep measuring on a real student laptop before claiming suitability there.

The baseline's first sample attributes 208.91 MiB to WebView2 processes, 6.23 MiB to PyDE, 13.59 MiB to its Python spare, and 1.17 MiB to its console host. Browser/GPU/renderer costs dominate. The warm spare is retained to preserve the measured Run advantage. A budget does not erase the measured gap with Thonny or prove that PyDE is the fastest or lightest editor.

The first fix build's balanced 20-Run retest measured **118.2 ms median / 130.7 ms p95** for PyDE and **250.1 / 281.2 ms** for Thonny. Private memory medians were **226.89 MiB / 69.88 MiB**. After a newline-heavy output loop reached the cutoff and stopped, this build used **518.70–560.57 MiB**, exceeding the recovery budget. The browser and renderer accounted for most of the increase. This prompted the 2,000-line retention fix.

### Final release retest

| Metric                                                           | PyDE              | Thonny            |
| ---------------------------------------------------------------- | ----------------- | ----------------- |
| Warm Run request to program timestamp, median (20 samples each)  | 111.6 ms          | 240.5 ms          |
| Warm Run request to program timestamp, p95                       | 138.6 ms          | 273.6 ms          |
| Idle process-family private memory, median (3 samples each)      | 212.45 MiB        | 70.02 MiB         |
| Private memory after the capped output loop and Stop (3 samples) | 248.91–249.19 MiB | Not stress-tested |

The final Run median is about 54% shorter in this workload. Idle memory remains roughly three times Thonny's; variation between sessions prevents attributing the small idle differences to these fixes. The measured output recovery dropped from a 531.19 MiB median before the line cap to 248.91 MiB with it, meeting the 384 MiB target. The 256 MiB idle target also passed. The retention notice and Stop were checked in the development window, including Latte and Mocha.

These are observed process-family costs with accessibility automation active, not peak or universal bounds. The newline limit does not count soft-wrapped visual rows; long wrapped output remains constrained by the character allowance. Repeat on student hardware and additional workloads before making broader resource claims. Raw samples, process-role profiles, executable hashes, and self-checks are recorded in [speed-fixes-2026-10-20.json](speed-fixes-2026-10-20.json).
