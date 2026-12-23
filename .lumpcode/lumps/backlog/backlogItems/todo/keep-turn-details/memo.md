# Notes for keep-turn-details

Recorded on 2026-12-22 while specifying `read-sessions`.

## Decided upstream

- `Turn` now holds `prompt: Prompt` and `reply: Reply`, where both start as `{ pub content: String }`, so richer parts can be added as fields without changing `Turn`'s field types.
- `read-sessions` extracts text blocks only (Layer 1). Non-text prompt parts (images, file attachments, links) and assistant non-text parts (tool calls, thinking) are ignored during `read-sessions` and belong here.
- Exact same-harness restoration relies on Layer 2 (native transcript locators + archived raw transcript in `mount-sessions`), while cross-harness moves rely on Layer 1 (`Prompt` + `Reply`).

## To decide

- How non-text prompt parts (pasted images, file attachments, links) are represented on `Prompt` alongside `content: String` (or as ordered content parts).
- How tool calls and outcomes are represented on `Reply` in a form common to Claude Code and dsh (kept separable from prose with name, input/output, and error status so cross-harness moves can budget tool previews independently; thinking blocks stay Layer 2 / omitted on cross-harness moves).
- Shape of the Layer 2 native transcript locator on `Turn` (e.g. Claude Code UUID/line span vs dsh `seq` range).
