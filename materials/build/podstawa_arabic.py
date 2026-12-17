"""Phase 25 stage 4a (2026-12-11): the 2026 primary podstawa (Dz.U. 2026 poz. 378) numbers its
działy 1., 2., 3. … where every earlier text numbers them I., II., III. … A part marked
`numbering='arabic'` in its podstawa_docs entry has its dział lines turned Roman before the
readers (podstawa_onecol, podstawa_dzialy) run, and its codes turned back after: the readers
stay as they are, and the codes are the text's own ("1.3", the requirement 3 of dział 1).

A dział line is "<n>. …" at its page's left margin whose n is the next dział's; items ("1)") and
anything numbered out of order are left alone, and the build's numbering check catches a dział
missed.
"""
import re

import podstawa_onecol as onecol
import podstawa_parse as parse

ARABIC = re.compile(r'^(\d+)\.\s+(\S.*)$')
LEADING_ROMAN = re.compile(r'^((?:ZR )?)([IVXL]+)(?=\.|$)')
FROM_ROMAN = {onecol.roman(n): n for n in range(1, 90)}


def to_roman(lines):
    """Turn the part's dział lines Roman, in place; the number of działy found."""
    left = {}
    for ln in lines:
        left[ln.page] = min(left.get(ln.page, ln.x0), ln.x0)
    n = 0
    for ln in lines:
        m = ARABIC.match(ln.text)
        if m and int(m.group(1)) == n + 1 and ln.x0 <= left[ln.page] + parse.ITEM_INDENT:
            n += 1
            ln.text = f'{onecol.roman(n)}. {m.group(2)}'
    return n


def _arabic(code):
    return LEADING_ROMAN.sub(lambda m: f'{m.group(1)}{FROM_ROMAN[m.group(2)]}', code)


def codes_back(reqs, sections):
    """Turn the codes of the part's requirements and headings back to the text's numbers."""
    for r in reqs:
        r.code = _arabic(r.code)
        if len(r.key) > 1 and r.key[1]:
            r.key = (r.key[0], str(FROM_ROMAN.get(r.key[1], r.key[1])), *r.key[2:])
    for s in sections:
        s['code'] = _arabic(s['code'])
