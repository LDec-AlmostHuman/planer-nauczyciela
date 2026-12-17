"""Phase 25 (2026-12-11): the detailed requirements (wymagania szczegółowe) of one subject, from
the classified lines of podstawa_pdf.py.

Layout of the LO / technikum annex (2018/467 Zał. 1 as replaced by 2024/1019), two columns:

    Treści nauczania – wymagania szczegółowe
    ZAKRES PODSTAWOWY            ZAKRES ROZSZERZONY
            I. Kształcenie literackie i kulturowe.          <- centred over both columns
            1. Czytanie utworów literackich. Uczeń:
    1) rozumie podstawy …        spełnia wymagania określone dla
       sytuuje utwory …          zakresu podstawowego, a ponadto:
    2) …                         1) odczytuje tekst …

Codes: zakres podstawowy `I.1.1` (section, subsection, item; `IV.1` when a section has no
subsections), zakres rozszerzony the same with `ZR ` in front (the CKE style). An item's text is
its lines joined word for word; sub-points a), b) stay inside it.
"""
import re
from dataclasses import dataclass, field

SECTION = re.compile(r'^([IVXL]+)\.\s+(.*)$')
SUBSECTION = re.compile(r'^(\d+)\.\s+(.*)$')
ITEM = re.compile(r'^(\d+)\)\s*(.*)$')
# The extended range's cell opens with "(Uczeń) spełnia wymagania określone dla zakresu
# podstawowego, a ponadto:" - not a requirement.
ZR_INTRO = (
    'spełnia wymagania określone dla',
    'zakresu podstawowego, a ponadto:',
    'zakresu podstawowego, a ponadto',
    # "spełnia wymagania określone dla zakresu podstawowego." - nothing more in this subsection.
    'zakresu podstawowego.',
    # Historia (2026-12-11) wraps the same sentence one word later, and twice leaves out
    # "określone".
    'spełnia wymagania określone dla zakresu',
    'spełnia wymagania dla zakresu',
    'podstawowego, a ponadto:',
    'podstawowego, a ponadto',
    'podstawowego.',
)
# How far right of a column's left edge an item number may start (continuation lines hang
# 12-18 pt further in).
ITEM_INDENT = 6.0


@dataclass
class Req:
    code: str
    number: int
    key: tuple
    lines: list = field(default_factory=list)
    page: int = 0
    # Footnote references of its lines (podstawa_pdf.Line.notes).
    notes: list = field(default_factory=list)
    # The heading's lead-in its items continue (chemia XXI, 2026-12-11: "Uczeń wyszukuje,
    # porządkuje, porównuje i prezentuje informacje:" + "o właściwościach …").
    lead: str = ''
    # A line of it had a math-font word (podstawa_pdf.Line.math).
    math: bool = False
    # Its PDF breaks words at line ends (join's `soft`).
    soft: bool = False

    @property
    def body(self):
        """The item as printed."""
        return join(self.lines, self.soft)

    @property
    def text(self):
        """The requirement: the item, after its heading's lead-in when it has one - the shape
        of every other requirement, which opens with its verb."""
        return f'{self.lead} {self.body}' if self.lead else self.body


# The conjunction after a suspended hyphen ("α- i β-", "mono- lub disacharydy").
SUSPENDED = re.compile(r'^(i|a|lub|oraz|albo|czy)\s')


def join(lines, soft=False):
    """Lines of one item as one paragraph. A line break is a space; the PDFs of 2018-2024 set
    no soft hyphens (checked against ISAP's HTML in podstawa_check.py). Those of 2025-2026
    (`soft`: edukacja obywatelska, wychowanie fizyczne, edukacja zdrowotna, 2026-12-11) do -
    "prowadzą-" + "cych" is one word - and repeat a compound's hyphen on the next line, which
    tells the two apart.
    Except inside a hyphenated compound (historia, 2026-12-11): a line ending in a letter and "-"
    breaks a compound, which joins without a space ("społeczno-" + "gospodarcze"), and Polish
    typesetting repeats the hyphen on the next line, which goes ("polsko-" + "-litewskiej" ->
    "polsko-litewskiej"). An en dash, or a hyphen after a space, is punctuation and keeps it.
    A suspended hyphen keeps its space too (chemia, 2026-12-11: "(α-" + "i β-)" - the next line
    opens with a conjunction)."""
    out = ''
    for ln in lines:
        ln = ln.strip()
        if soft and re.search(r'\w-$', out) and re.match(r'[a-ząćęłńóśźż]', ln) and not SUSPENDED.match(ln):
            out = out[:-1] + ln
        elif re.search(r'\w-$', out) and not SUSPENDED.match(ln):
            out += ln[1:] if ln.startswith('-') else ln
        else:
            out = f'{out} {ln}' if out else ln
    return re.sub(r'\s+', ' ', out).strip()


def is_marker(text, marker):
    """A line is a part's marker: its whole text, or - stage 4a (2026-12-11), a marker ending in
    "…" - a line it opens (the first line of a paragraph, whose wrapping is the PDF's)."""
    return text == marker or (marker.endswith('…') and text.startswith(marker[:-1]))


def region(lines, starts, ends, keep=False):
    """The lines after the markers `starts` (line texts, met in this order) up to (not including)
    the first line equal to one of `ends`. Starting after the table header keeps the paragraph
    above the table out of the column margins. `keep` (stage 4a): from the last marker on - a
    part that opens with its own first paragraph (podstawa_de)."""
    out, inside, want = [], False, list(starts)
    for ln in lines:
        if not inside:
            if is_marker(ln.text, want[0]):
                want.pop(0)
                inside = not want
                if inside and keep:
                    out.append(ln)
            continue
        if any(is_marker(ln.text, e) for e in ends):
            break
        out.append(ln)
    if not inside:
        raise ValueError(f'start markers not found: {want!r}')
    return out


def _row(lines):
    """The table row of each line: a heading (a line spanning both columns) opens a new one."""
    rows, n = [], 0
    for ln in lines:
        if ln.kind == 'span':
            n += 1
        rows.append(n)
    return rows


def _margins(lines):
    """Left edge of the item numbers of each column in each table row on each page.
    Per row, not per page (2026-12-11): historia p149 shifts one row's right column 7 pt right of
    the row above it, which a page-wide minimum took for continuation lines. And from numbered
    lines only: in historia XXV the numbers stand 7 pt right of the ZR intro sentence above them
    (continuation lines hang a further 18 pt in, so the smallest numbered line is an item)."""
    m = {}
    for ln, row in zip(lines, _row(lines)):
        if ITEM.match(ln.text):
            k = (row, ln.page, ln.kind)
            m[k] = min(m.get(k, ln.x0), ln.x0)
    return m


def heading_title(text):
    """A heading's title as the table prints it, without its numbering and the closing "Uczeń:"
    ("1. Czytanie utworów literackich. Uczeń:" -> "Czytanie utworów literackich")."""
    # Stage 3d (2026-12-11): szkoła policealna names its learner "Słuchacz:".
    t = re.sub(r'\s*(?:Uczeń|Słuchacz):\s*$', '', text.strip())
    # Historia (2026-12-11): "Rewolucje XVIII w." - the period of a short lower-case abbreviation
    # ("w." for wiek, "r." for rok) stays.
    if re.search(r'(?<!\w)[a-ząćęłńóśźż]{1,2}\.$', t):
        return t
    return t[:-1].strip() if t.endswith('.') else t


def two_columns(lines, log, sections=None):
    """Requirements of a ZP | ZR table. `lines` in reading order; `log` collects anything that
    is neither a heading, an item, an item's continuation nor the ZR intro - to be read.
    `sections` (2026-12-11, the prompt budget) collects the official headings as
    {'code': 'I.1', 'title': 'Czytanie utworów literackich'} in reading order."""
    sections = [] if sections is None else sections
    margins, rows = _margins(lines), _row(lines)
    reqs = []
    section, sub = None, None
    current = {'left': None, 'right': None}
    last_heading = False
    for ln, row in zip(lines, rows):
        t = ln.text
        if ln.kind == 'span':
            if t in ('ZAKRES PODSTAWOWY', 'ZAKRES ROZSZERZONY'):
                continue
            s, n = SECTION.match(t), SUBSECTION.match(t)
            if s:
                section, sub = s.group(1), None
                sections.append({'code': section, 'title': heading_title(s.group(2))})
            elif n:
                sub = int(n.group(1))
                sections.append({'code': f'{section}.{sub}', 'title': heading_title(n.group(2))})
            elif last_heading:
                # A heading's second line.
                sections[-1]['title'] = heading_title(sections[-1]['title'] + ' ' + t)
                continue
            else:
                log.append(f'p{ln.page} span line, not a heading: {t}')
                continue
            current = {'left': None, 'right': None}
            last_heading = True
            continue
        last_heading = False
        if t in ('ZAKRES PODSTAWOWY', 'ZAKRES ROZSZERZONY'):
            continue
        col = ln.kind
        m = ITEM.match(t)
        if m and ln.x0 <= margins[(row, ln.page, col)] + ITEM_INDENT:
            if section is None:
                log.append(f'p{ln.page} item before any section: {t}')
                continue
            n = int(m.group(1))
            prefix = 'ZR ' if col == 'right' else ''
            code = f'{prefix}{section}.{sub}.{n}' if sub else f'{prefix}{section}.{n}'
            r = Req(code, n, (col, section, sub), [m.group(2)], ln.page, list(ln.notes))
            r.math = ln.math
            reqs.append(r)
            current[col] = r
        elif current[col] is not None:
            current[col].lines.append(t)
            current[col].notes += ln.notes
            current[col].math = current[col].math or ln.math
        elif col == 'right' and (rest := _intro_rest(t)) is not None:
            # Historia (2026-12-11): "podstawowego, a ponadto charakteryzuje sytuację …" - the
            # unnumbered requirement starts on the intro's own line.
            code = f'ZR {section}.{sub}' if sub else f'ZR {section}'
            r = Req(code, 0, (col, section, sub, 'whole'), [rest], ln.page)
            r.math = ln.math
            reqs.append(r)
            current[col] = r
        elif col == 'left' and section is not None and not ITEM.match(t):
            # Historia XLIV (2026-12-11): a row whose zakres podstawowy is one unnumbered
            # requirement ("rozpoznaje osiągnięcia w dziedzinie kultury i nauki …") - it takes the
            # heading's own code, `XLIV`, as ZR III.2 does in polski.
            code = f'{section}.{sub}' if sub else section
            r = Req(code, 0, (col, section, sub, 'whole'), [t], ln.page)
            r.math = ln.math
            reqs.append(r)
            current[col] = r
        elif col == 'right' and t in ZR_INTRO:
            # "… a ponadto" without a colon: one unnumbered requirement follows (III.2 Mówienie
            # i pisanie: "tworzy spójne wypowiedzi w następujących formach: …") - it takes the
            # subsection's own code, `ZR III.2`.
            if t.endswith('a ponadto'):
                code = f'ZR {section}.{sub}' if sub else f'ZR {section}'
                r = Req(code, 0, (col, section, sub, 'whole'), [], ln.page)
                reqs.append(r)
                current[col] = r
            continue
        else:
            log.append(f'p{ln.page} {col} line outside an item: {t}')
    return reqs


def _intro_rest(t):
    """The requirement text after "… a ponadto " on an intro line, or None."""
    for lead in ('zakresu podstawowego, a ponadto ', 'podstawowego, a ponadto '):
        if t.startswith(lead) and t[len(lead):].strip():
            return t[len(lead):].strip()
    return None


def numbering(reqs, log):
    """Items of each (column, section, subsection) must be numbered 1, 2, 3 … and codes unique."""
    seen, groups = set(), {}
    for r in reqs:
        if r.code in seen:
            log.append(f'duplicate code {r.code}')
        seen.add(r.code)
        groups.setdefault(r.key, []).append(r.number)
    for key, ns in groups.items():
        if ns != list(range(1, len(ns) + 1)) and ns != [0]:
            log.append(f'numbering {key}: {ns}')
    for r in reqs:
        # Edukacja wczesnoszkolna's lettered requirements (stage 4b, 2026-12-11: "1.1.a")
        # end as printed, with the comma that joins them to the next.
        ends = ';.:,' if re.search(r'\.[a-z]$', r.code) else ';.:'
        if not r.text:
            log.append(f'empty text {r.code}')
        elif r.text[-1] not in ends:
            log.append(f'{r.code} does not end with ; or . : …{r.text[-40:]}')
        if 'Dziennik Ustaw' in r.text or re.search(r'\bPoz\. \d', r.text):
            log.append(f'{r.code} holds a page header: {r.text[:60]}')
