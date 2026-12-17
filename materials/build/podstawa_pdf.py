"""Phase 25 (2026-12-11): the lines of an official Dziennik Ustaw PDF, from the word coordinates
of `pdftotext -bbox-layout` (run offline in the office image, see podstawa_build.py).

The downloaded PDFs and their extracts are data only: this module reads the XHTML with regular
expressions and never runs or imports anything from them.

Why coordinates and not the plain text layer: the core-curriculum annexes print the detailed
requirements as a two-column table (ZAKRES PODSTAWOWY | ZAKRES ROZSZERZONY), and the plain text
layer interleaves the two columns page by page. With coordinates each line can be put in its
column, and the hanging indent tells an item's first line from its continuation lines.
"""
import html
import re
from dataclasses import dataclass, field

import podstawa_glyphs as glyphs

PAGE = re.compile(r'<page width="([\d.]+)" height="([\d.]+)">(.*?)</page>', re.S)
LINE = re.compile(
    r'<line xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">(.*?)</line>', re.S
)
WORD = re.compile(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">([^<]*)</word>')

# The page header band: "Dziennik Ustaw", the page numbers ("– 31 –", printed twice in the 2024
# annexes, as the annex keeps its own numbering) and "Poz. 1019". Body text starts at y ~ 76.
HEADER_Y = 66.0
# A gap this wide inside one extracted line means two table cells were merged into one line.
CELL_GAP = 9.0


@dataclass
class Line:
    page: int
    x0: float
    y0: float
    x1: float
    text: str
    # 'left' / 'right' (a table cell), 'span' (crosses the column boundary: a heading or a
    # full-width paragraph), set by `classify`.
    kind: str = field(default='')
    # Footnote references dropped from the line ("5)" - fizyka: "Wymaganie fakultatywne").
    notes: list = field(default_factory=list)
    # A word of it was set in the math font, whose text layer is not to be trusted
    # (podstawa_glyphs): its requirement needs a transcription checked against the page.
    math: bool = False


def _words(body):
    """[x0, x1, text, height, footnote references after it, top, bottom, math font] of each
    word; math letters undoubled (podstawa_glyphs)."""
    out = []
    for m in WORD.finditer(body):
        raw = html.unescape(m.group(5)).replace('﻿', '').strip()
        t = glyphs.undouble(raw)
        if t:
            top, bottom = float(m.group(2)), float(m.group(4))
            out.append([float(m.group(1)), float(m.group(3)), t, bottom - top, [], top, bottom, bool(glyphs.MATH.search(raw))])
    return out


# The footnote lines `_footnotes` dropped, for the coverage check (podstawa_cover).
DROPPED = []

# Smaller than this share of the page's body text: a footnote, a sub- or superscript.
SMALL = 0.85
# Footnote text set a size below the body (2026/947: 10 pt under 11 pt).
NOTE = 0.95
# A footnote's number against its text: a superscript (0.65 of it in 2018-2026 Dz.U.).
MARK = 0.75
FOOTNOTE_REF = re.compile(r'^\d+\)$')


def _median(xs):
    xs = sorted(xs)
    return xs[len(xs) // 2] if xs else 0.0


def _footnotes(rows, body):
    """Drop the footnotes of one page (fizyka, 2026-12-11): a small "5)" touching the word before
    it is a reference - dropped from the text and kept in `notes`; a line set small with no body
    line below it is the footnote's own text."""
    out = []
    for y0, words in rows:
        kept = []
        for i, w in enumerate(words):
            small = w[3] < SMALL * body
            if small and kept and FOOTNOTE_REF.match(w[2]) and w[0] - words[i - 1][1] < TOUCH:
                kept[-1][4].append(w[2])
                # The word takes the reference's place: punctuation touching the reference
                # touches it (2026-12-11, 2026/947: "zm." + "3)" + ")," is "zm.),").
                kept[-1][1] = max(kept[-1][1], w[1])
            else:
                kept.append(w)
        out.append((y0, kept))
    big = lambda ws: _median([w[3] for w in ws]) >= SMALL * body  # noqa: E731
    smaller = lambda ws: _median([w[3] for w in ws]) < NOTE * body  # noqa: E731
    # The page's footnotes open with a number set small against its own text - a superscript:
    # fizyka "5)" 8.7 pt by 13.4 pt text, edukacja zdrowotna 2026/947 "3)" 6.6 pt by 10 pt. An
    # item's number is its text's size, even in a table set smaller than the body (wychowanie
    # fizyczne 2025/1035: 9 pt under 11 pt - whose last rows on a page the size rule alone took
    # for footnotes, 2026-12-11). The number stands first in its row or alone beside the text.
    notes_at = None
    for y0, ws in out:
        if not ws or not FOOTNOTE_REF.match(ws[0][2]):
            continue
        text = ws[1:] or [w for y, other in out if abs(y - y0) <= 2.0 for w in other if w[0] > ws[0][1]]
        if text and ws[0][3] < MARK * min(w[3] for w in text):
            notes_at = y0
            break
    last_body = max((y0 for y0, ws in out if ws and big(ws)), default=0)
    # From the opening number down: rows set small (under the last body row, or a size below the
    # body - 2026/947's 10 pt notes under 11 pt) and the numbers standing alone.
    note = lambda y0, ws: notes_at is not None and y0 >= notes_at - 2.0 and (  # noqa: E731
        (y0 > last_body and not big(ws)) or smaller(ws) or (len(ws) == 1 and FOOTNOTE_REF.match(ws[0][2]))
    )
    keep = [(y0, ws) for y0, ws in out if ws and not note(y0, ws)]
    DROPPED.extend(' '.join(w[2] for w in ws) for y0, ws in out if ws and (y0, ws) not in keep)
    return keep


# Words this close (pt) touch: a sub- or superscript set as its own word next to the one it
# belongs to (chemia "CaCO" + "3", biologia "NAD" + "+", 2026-12-11). They join without a space;
# spaces between words are 2 pt and more.
TOUCH = 0.5


def _script(w, base):
    """`w` written raised or lowered when it is a smaller word of letters, digits or signs
    touching `base`: top-aligned with it is a superscript (NAD⁺, a³, sin²), bottom-aligned a
    subscript (CaCO₃)."""
    if w[3] >= SMALL * base[3] or not glyphs.SCRIPT.match(w[2]):
        return w[2]
    raised = abs(w[5] - base[5]) < abs(w[6] - base[6])
    return glyphs.scripted(w[2], raised)


def _join(words):
    """The line's text: touching words without a space, a small one among them raised or lowered
    against its neighbour (the word before it, or after it for a prefix: ²³⁵U)."""
    texts = []
    for i, w in enumerate(words):
        before = i and w[0] - words[i - 1][1] < TOUCH
        after = i + 1 < len(words) and words[i + 1][0] - w[1] < TOUCH
        t = w[2]
        if before:
            t = _script(w, words[i - 1])
        if t == w[2] and after:
            t = _script(w, words[i + 1])
        texts.append(t)
    out = texts[0]
    for i in range(1, len(words)):
        out += texts[i] if words[i][0] - words[i - 1][1] < TOUCH else f' {texts[i]}'
    return out


def read(path, first_page):
    """Every body line of every page, in page order: header band and empty lines dropped. A line
    whose words have a wide gap is split there (two cells merged by the extractor)."""
    text = open(path, encoding='utf-8').read()
    pages = []
    for i, m in enumerate(PAGE.finditer(text)):
        lines = []
        rows = []
        for lm in LINE.finditer(m.group(3)):
            y0 = float(lm.group(2))
            if y0 < HEADER_Y:
                continue
            words = _words(lm.group(5))
            if words:
                rows.append((y0, words))
        body = _median([w[3] for _, ws in rows for w in ws])
        for y0, words in _footnotes(rows, body):
            parts, cur = [], [words[0]]
            for w in words[1:]:
                if w[0] - cur[-1][1] > CELL_GAP:
                    parts.append(cur)
                    cur = [w]
                else:
                    cur.append(w)
            parts.append(cur)
            for p in parts:
                notes = [n for w in p for n in w[4]]
                math = any(w[7] for w in p)
                lines.append(Line(first_page + i, p[0][0], y0, p[-1][1], _join(p), notes=notes, math=math))
        pages.append(_numbers(lines))
    return pages


# A list dash ("−", "–") too (2026-12-11, łacina z kulturą's zakres rozszerzony): set 0.2 pt
# below its text, it sorted after it and closed the line above ("verba deponentia; −").
BARE_NUMBER = re.compile(r'^(\d+\)|[a-z]\)|\d+\.|[IVXL]+\.|[−–])$')


def _numbers(lines):
    """Some pages set an item number ("2)") or a list dash as its own word, off its text's
    baseline, so it would sort after the text. Glue it to the text that starts just right of it on
    the same row."""
    out, used = [], set()
    for i, n in enumerate(lines):
        if not BARE_NUMBER.match(n.text):
            continue
        best = None
        for j, t in enumerate(lines):
            if j == i or j in used or abs(t.y0 - n.y0) > 4.0:
                continue
            if 0 <= t.x0 - n.x1 <= 25.0 and (best is None or t.x0 < lines[best].x0):
                best = j
        if best is not None:
            t = lines[best]
            lines[best] = Line(
                t.page, n.x0, min(t.y0, n.y0), t.x1, f'{n.text} {t.text}', notes=n.notes + t.notes, math=n.math or t.math
            )
            used.add(i)
    for i, ln in enumerate(lines):
        if i not in used:
            out.append(ln)
    return out


def classify(pages, boundary):
    """Put each line in its column: wholly left or right of `boundary`, or spanning it."""
    for lines in pages:
        for ln in lines:
            if ln.x1 <= boundary:
                ln.kind = 'left'
            elif ln.x0 >= boundary:
                ln.kind = 'right'
            else:
                ln.kind = 'span'
    return pages


def flat(pages):
    """All lines in reading order for one stream: page, then top to bottom, then left to right."""
    out = []
    for lines in pages:
        out.extend(sorted(lines, key=lambda l: (round(l.y0, 0), l.x0)))
    return out
