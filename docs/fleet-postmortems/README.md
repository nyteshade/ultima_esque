# Fina fleet post-mortems

One file per Fina fleet job that fell short in any way: a failure, a wrong claim I had to catch, or friction on Fina's side, even when the work itself landed. Each file says what went wrong, sorted into the model's fault, the brief's fault and Fina's fault, and ends with the exact prompt the job was given.

The point is to make Fina stronger.

## Issues seen more than once

1. **The final report ends mid-sentence** (1e10aab2, 94fa6f4e, f41620b4). The cause is not known: it could be the model's output limit or Fina cutting the stored text. Fina should say which, and let the summary be paged or kept as a file.
2. **`verify_my_worktree` does not run**, because the ultima_3d partition declares no pipelines (a46ef3cb, 30ea29ca).
3. **Worktrees lack `node_modules` and the built world**, so workers must install, and tests that read the world fail for reasons unrelated to the change (30ea29ca).
4. **An approval id that outlives a restart gives a false "nothing was dispatched"** when the job did run (a845b7e1).
5. **A summary that contradicts its own diff** about which files changed (30ea29ca). Fina could check the summary's file claims against the diff.
6. **Workers wait on a person to use paths the brief named** (d50d03bd, 0bc66060), and the orchestrator cannot answer them. `verify_my_worktree` also failed to run again (5e071a4c).
7. **Example commands not tried before being written into docs** (047f3ac1): a `--world` path that is wrong from the folder the commands run in. Fixed by hand.
8. **Worker sandboxes have no GPU** (182967c2): workers cannot run the game, take pictures or run frame-time benches, so every visual or speed change must be checked by the orchestrator after merge.
9. **A shared cargo build folder is unsafe** (measured by job f5929940): cargo then reported success for a worker whose own code had a syntax error (5 of 5 runs), and incremental builds were about 4 times slower. Workers should keep their own build folders.
10. **A worker committed thousands of build files** (d50d03bd): 5,537 incremental-build files in a build folder `.gitignore` did not cover, which my brief had named. Fina could warn when a commit adds a great many files or build-output paths.
11. **A worker's claim about its commit was false** (4335681a): it said its logs were not committed when they were. Fina could check such claims against the branch.
12. **A job ended in review with a failing test** (3eb02076), handed back as "out of scope" though the fix followed from its own change. A RED/GREEN flag from the worker's last test run would help, and so would a brief rule on fixing what the change itself breaks.
13. **A worker stopped mid-task with no changes and was marked for review** (19f42969). Its last words were "Let me write the new hair geometry." Fina should not mark such a job ready for review: an empty diff, a closing message that promises future work, and no checks run should send it to failed, or nudge the worker to continue.
14. **The GPU slot cannot be chosen by slot** (2026-11-28): `delegate` takes `purpose` slm, llm or frontier, but refuses `gpu` ("Unknown purpose 'gpu'. Use slm | llm | frontier, or pass an explicit `model`"). Yet `list_route_lanes` lists a `gpu` tier. To follow whatever model the person puts in that slot, the orchestrator has to read the slot first and pass the model by name. A `purpose: "gpu"` would do it in one step.
15. **A network GPU model cannot be named to `delegate`** (2026-11-28): with the GPU slot on `userSupplied:unsloth-breez-sd-gaming` / `unsloth/Qwen3.8-Flash-Next-GGUF` (state `serving`), every `model` spelling was refused. `custom:unsloth/Qwen3.8-Flash-Next-GGUF` gave "No model matches". `unsloth:unsloth/Qwen3.8-Flash-Next-GGUF` and `userSupplied:unsloth-breez-sd-gaming:unsloth/Qwen3.8-Flash-Next-GGUF` gave "not loaded on this Mac, and a dispatch does not load it": the model is treated as local. `list_model_catalog` lists no such model under the Unsloth provider. With no `purpose: "gpu"` (item 14), a network GPU slot cannot be reached by delegation at all.
16. **A job cut off by a connection error still lands in review** (de545bb2): 117 tool calls, an uncompiled 5-file diff, and a summary that is one unfinished sentence. See `2026-11-28-gpu-slot.md`, which also covers items 14 and 15.
17. **A repeat warning does not stop a loop** (de545bb2): the worker ran a command Fina had flagged as "failed 11 times in a row" again. Fina could refuse the call, or steer the worker, after N identical failures.
18. **A refused delegation answers `"status": "dispatched"`, `"ok": true`**, with the refusal only inside `result`.
19. **Rejecting a job deletes its branch at once** (de545bb2): the unfinished work could not be handed on by branch name. Its commit (246dcbf) was found among git's loose commits and saved as `gpu-half-done/de545bb2`. Rejecting could keep the branch for a while, or offer "hand on to another worker".
20. **The frontier slot switched models without being asked** (99e68d0b): "deepseek/deepseek-v4.1-flash-1017 kept returning empty replies, so this job moved to the next model in the frontier routing pool: deepseek-flash". The work was good, and the summary said so plainly. But the owner had asked for 1017 alone, and a fallback mid-job mixes two models' work.
21. **Issue 1 again** (5d42a85e): a read-only study's report was cut off at step 4 of its plan, though every finding before that was exact and checked out. Briefs now ask for reports under 1,200 words.
22. **Out of credits mid-job** (f7e842e5, de0ce593, 2026-11-28): the OpenRouter account ran dry ("can only afford 3464" tokens), and both jobs stopped and were put in review. Both had committed their work, so nothing was lost but the face job's report. Fina could warn before credits run low, and keep the last full report, or write one from the diff, when a job stops this way.
