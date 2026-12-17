# Accessibility

This is a command-line tool. Accessibility commitments:

- Output is plain text (or JSON with `--format json`), readable by screen
  readers and pipeable into other tools. No colour-only meaning: rankings
  and breaches are always labelled in words and numbers.
- No interactive prompts, animations, or time-limited input.
- Errors go to stderr with a plain-language message and a non-zero exit
  code, never a stack trace alone.
- Documentation uses headings, lists and code blocks that render well with
  assistive technology; terminal demos are given as text, not screenshots.

Found an accessibility problem? Please open an issue — it will be treated
as a bug.
