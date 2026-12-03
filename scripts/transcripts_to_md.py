#!/usr/bin/env python3
"""Render Claude Code session transcripts (JSONL) as readable Markdown.

Usage: transcripts_to_md.py RAW_DIR OUT_DIR [--max-result-chars N]

RAW_DIR holds one folder per session, as collect-transcripts.sh writes it:
    RAW_DIR/<session-id>/<session-id>.jsonl
    RAW_DIR/<session-id>/subagents/agent-<id>.jsonl   (when subagents ran)

Each session becomes OUT_DIR/<session-id>.md with its subagent transcripts appended.
The raw JSONL stays the complete record; the Markdown is the copy people read.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def load(path: Path) -> list[dict]:
    entries = []
    with path.open(encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            line = line.strip()
            if not line:
                continue
            try:
                entry = json.loads(line)
            except json.JSONDecodeError:
                print(f"warning: {path.name}:{number} is not valid JSON, skipped", file=sys.stderr)
                continue
            if isinstance(entry, dict):
                entries.append(entry)
    return entries


def clip(text: str, limit: int) -> str:
    if limit <= 0 or len(text) <= limit:
        return text
    return f"{text[:limit]}\n... [{len(text) - limit} more characters in the raw transcript]"


def fence(text: str, lang: str = "") -> str:
    """Wrap text in a code fence longer than any backtick run inside it."""
    longest = run = 0
    for char in text:
        run = run + 1 if char == "`" else 0
        longest = max(longest, run)
    ticks = "`" * max(3, longest + 1)
    return f"{ticks}{lang}\n{text}\n{ticks}"


def result_text(content: object) -> str:
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        parts = []
        for block in content:
            if isinstance(block, dict):
                if block.get("type") == "text":
                    parts.append(str(block.get("text", "")))
                else:
                    parts.append(f"[{block.get('type', 'block')}]")
        return "\n".join(parts)
    return json.dumps(content, ensure_ascii=False)


def header(entries: list[dict], title: str) -> list[str]:
    times = [e["timestamp"] for e in entries if e.get("timestamp")]
    versions = sorted({str(e["version"]) for e in entries if e.get("version")})
    models = sorted(
        {
            str(e["message"]["model"])
            for e in entries
            if e.get("type") == "assistant"
            and isinstance(e.get("message"), dict)
            and e["message"].get("model")
        }
    )
    cwd = next((e["cwd"] for e in entries if e.get("cwd")), "")
    lines = [f"# {title}", ""]
    if times:
        lines.append(f"- Time: {times[0]} to {times[-1]}")
    if models:
        lines.append(f"- Model: {', '.join(models)}")
    if versions:
        lines.append(f"- Claude Code: {', '.join(versions)}")
    if cwd:
        lines.append(f"- Directory: `{cwd}`")
    lines.append("")
    return lines


# Text blocks that Claude Code or the IDE add to a user turn, as opposed to what the person typed.
INJECTED_PREFIXES = (
    "<system-reminder>",
    "<ide_",
    "<command-",
    "<local-command",
    "<user-prompt-submit-hook>",
    "Caveat:",
)


def collapsed(summary: str, text: str, limit: int) -> str:
    return f"<details><summary>{summary}</summary>\n\n{fence(clip(text, limit))}\n\n</details>\n"


def render(entries: list[dict], title: str, limit: int, prompt_label: str) -> str:
    out = header(entries, title)
    turn = 0
    for entry in entries:
        kind = entry.get("type")
        message = entry.get("message")
        stamp = entry.get("timestamp", "")
        side = " (subagent)" if entry.get("isSidechain") else ""

        if kind == "user" and isinstance(message, dict):
            content = message.get("content")
            if isinstance(content, str):
                content = [{"type": "text", "text": content}]
            if not isinstance(content, list):
                continue
            typed, injected = [], []
            for block in content:
                if isinstance(block, dict) and block.get("type") == "text":
                    text = str(block.get("text", ""))
                    is_injected = entry.get("isMeta") or text.lstrip().startswith(INJECTED_PREFIXES)
                    (injected if is_injected else typed).append(text)
            if typed:
                turn += 1
                out.append(f"## {turn}. {prompt_label}{side} · {stamp}\n\n" + "\n\n".join(typed) + "\n")
            for text in injected:
                out.append(collapsed(f"Context added by Claude Code{side}", text, limit))
            for block in content:
                if not isinstance(block, dict):
                    continue
                block_type = block.get("type")
                if block_type == "tool_result":
                    label = "Tool error" if block.get("is_error") else "Tool result"
                    text = clip(result_text(block.get("content")), limit)
                    out.append(f"<details><summary>{label}</summary>\n\n{fence(text)}\n\n</details>\n")
                elif block_type == "image":
                    out.append("_[image attached]_\n")

        elif kind == "assistant" and isinstance(message, dict):
            for block in message.get("content") or []:
                if not isinstance(block, dict):
                    continue
                block_type = block.get("type")
                if block_type == "text" and str(block.get("text", "")).strip():
                    out.append(f"**Claude**{side} · {stamp}\n\n{block['text']}\n")
                elif block_type == "thinking" and str(block.get("thinking", "")).strip():
                    out.append(
                        f"<details><summary>Claude's reasoning{side}</summary>\n\n"
                        f"{fence(str(block['thinking']))}\n\n</details>\n"
                    )
                elif block_type == "tool_use":
                    name = block.get("name", "tool")
                    payload = json.dumps(block.get("input", {}), indent=2, ensure_ascii=False)
                    # Tool inputs carry the code Claude wrote, so they get a much larger budget.
                    input_limit = max(limit, 20_000) if limit > 0 else 0
                    out.append(f"**Tool call: {name}**{side}\n\n{fence(clip(payload, input_limit), 'json')}\n")

        elif kind == "attachment":
            attachment = entry.get("attachment") or {}
            if attachment.get("type") == "queued_command":
                # A message that arrives while Claude is working is stored here, not as a user turn.
                text = result_text(attachment.get("prompt"))
                if (attachment.get("origin") or {}).get("kind") == "human":
                    turn += 1
                    out.append(f"## {turn}. {prompt_label}{side}, sent while Claude was working · {stamp}\n\n{text}\n")
                else:
                    out.append(collapsed(f"Context added by Claude Code{side}", text, limit))
                continue
            name = attachment.get("displayPath") or attachment.get("filename") or ""
            out.append(f"_[attachment: {attachment.get('type', 'unknown')} {name}]_\n")

    return "\n".join(out)


def subagent_title(path: Path) -> str:
    meta = path.with_suffix(".meta.json")
    if meta.is_file():
        try:
            data = json.loads(meta.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            data = {}
        for key in ("agentType", "subagent_type", "description"):
            if isinstance(data, dict) and data.get(key):
                return f"Subagent: {data[key]} ({path.stem})"
    return f"Subagent: {path.stem}"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("raw_dir", type=Path)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument(
        "--max-result-chars",
        type=int,
        default=4000,
        help="clip long tool results and injected context (0 keeps everything)",
    )
    args = parser.parse_args()

    if not args.raw_dir.is_dir():
        print(f"{args.raw_dir} is not a directory", file=sys.stderr)
        return 1
    args.out_dir.mkdir(parents=True, exist_ok=True)

    written = 0
    for session_dir in sorted(p for p in args.raw_dir.iterdir() if p.is_dir()):
        main_files = sorted(session_dir.glob("*.jsonl"))
        if not main_files:
            continue
        parts = [
            render(load(path), f"Session {path.stem}", args.max_result_chars, "Prompt")
            for path in main_files
        ]
        subagents = session_dir / "subagents"
        if subagents.is_dir():
            parts.extend(
                render(load(path), subagent_title(path), args.max_result_chars, "Task from the main session")
                for path in sorted(subagents.glob("*.jsonl"))
            )
        target = args.out_dir / f"{session_dir.name}.md"
        target.write_text("\n\n---\n\n".join(parts), encoding="utf-8")
        written += 1
        print(f"wrote {target}")

    if written == 0:
        print(f"no sessions found in {args.raw_dir}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
