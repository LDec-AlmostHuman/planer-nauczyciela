"""Phase 25 (2026-12-11): the coverage check of a one-column part - every word of the official
text is in the parsed data.

The crop check (podstawa_build) proves that each parsed requirement stands whole in pdftotext's
own crop of the pages. It cannot see a line the parser never turned into anything: on
2026-12-11 a zakres rozszerzony intro that swallowed lines up to the next colon lost twenty-odd
requirements of matematyka with every other check passing. This check reads the other way. In
the same crop, cut at the part's own markers, every word must be found in a requirement, a
heading or a lead-in; what may be left are the words of the structure itself ("Zakres
podstawowy. Uczeń:", the intro sentence) and the footnotes the line reader drops on purpose.

Words are compared as a multiset of lower-case letter runs (two letters or more): formulas and
item numbers drop out, and the order is the crop check's business.
"""
import re
from collections import Counter

import podstawa_glyphs as glyphs
import podstawa_parse as parse

# The structure's own words: the scope lines and the zakres rozszerzony's intro. Stage 3d
# (2026-12-11): "Słuchacz:", szkoła policealna's "Uczeń:".
STRUCTURE = set(
    'zakres podstawowy rozszerzony uczeń słuchacz spełnia wymagania określone dla zakresu podstawowego '
    'ponadto'.split()
)
WORD = re.compile(r'[^\W\d_]{2,}')


def words(text):
    return Counter(WORD.findall(glyphs.fold(text).lower()))


def cut(crop, starts, ends, keep=False):
    """The crop's lines after the `starts` markers (met in this order) up to the first `ends`
    line - as podstawa_parse.region cuts the reader's lines."""
    out, inside, want = [], False, list(starts)
    for line in crop.splitlines():
        t = re.sub(r'\s+', ' ', line).strip()
        if not inside:
            if parse.is_marker(t, want[0]):
                want.pop(0)
                inside = not want
                if inside and keep:
                    out.append(t)
            continue
        if any(parse.is_marker(t, e) for e in ends):
            break
        out.append(t)
    if not inside:
        raise ValueError(f'start markers not found in the crop: {want!r}')
    return '\n'.join(out)


def uncovered(crop, starts, ends, parsed, dropped, soft=False, keep=False):
    """Words of the cut crop that no parsed text holds (beyond the structure's own words):
    `parsed` the requirement bodies, headings and lead-ins, `dropped` the reader's footnotes.
    `soft`: the PDF breaks words at line ends, as podstawa_parse.join reads them."""
    have = Counter()
    for t in list(parsed) + list(dropped):
        have += words(t)
    text = cut(crop, starts, ends, keep)
    if soft:
        # As podstawa_parse.join: a suspended hyphen keeps its space (EW 2026, stage 4b:
        # "nektaro-" + "i pyłkodajnymi").
        text = re.sub(r'(?<=\w)-\n(?=[a-ząćęłńóśźż])(?!(?:i|a|lub|oraz|albo|czy)\s)', '', text)
    left = words(text) - have
    return Counter({w: n for w, n in left.items() if w not in STRUCTURE})
