"""Phase 25 (2026-12-11): requirements of a core-curriculum part printed in one column - the
sciences, informatyka and the subjects with one range (2018/467 Zał. 1 as replaced by 2024/1019):

    I. Chemizm życia.                         a dział (Roman), its title may wrap to "Uczeń:"
    1. Składniki nieorganiczne. Uczeń:        a subsection (biologia), optional
    1) przedstawia znaczenie …                an item; continuation lines hang further in
    Zakres podstawowy. Uczeń:                 matematyka, informatyka: the two ranges inside one
    Zakres rozszerzony. Uczeń spełnia …:      dział, each numbered from 1 (ZR items get `ZR `)

A part (`prefix` 'ZR ') is a zakres rozszerzony printed on its own (geografia, biologia …): its
działy are its own ("ZR I"), its codes carry the prefix.

Guards against a continuation line read as structure: a dział must carry the next Roman number,
a subsection the next number and sit at the left margin; items are told from continuation lines
by their indent, per row as in the two-column table (podstawa_parse.two_columns).
"""
import re

import podstawa_parse as parse

DZIAL = re.compile(r'^([IVXL]+)\.\s+(\S.*)$')
SUB = re.compile(r'^(\d+)\.\s+(\S.*)$')
# "Zakres podstawowy." / "Zakres podstawowy. Uczeń:" - items follow; "Zakres podstawowy. Uczeń
# rozwiązuje zadania optymalizacyjne …" (matematyka XIII) - one unnumbered requirement.
SCOPE_ZP = re.compile(r'^Zakres podstawowy\.(?:\s+Uczeń(?::|\s+(\S.*)))?$')
# Informatyka (2026-12-11, as in ISAP's 2018 text): "I + II. Zakres rozszerzony. Uczeń spełnia …"
# - a zakres rozszerzony block for działy I and II together, numbered from 1: `ZR I+II.1`, under
# the heading "I+II" titled with its printed words.
JOINT = re.compile(r'^([IVXL]+(?: \+ [IVXL]+)+)\.\s+(Zakres rozszerzony)\.(.*)$')
SCOPE_ZR = re.compile(r'^Zakres rozszerzony\.(.*)$')
# The zakres rozszerzony's intro sentence, "Uczeń spełnia wymagania określone dla zakresu
# podstawowego, a ponadto", may wrap over lines; after it, ":" and items, or the text of one
# unnumbered requirement on the same line or the next (matematyka IV: "… a ponadto" /
# "rozwiązuje układy równań …"). The intro never swallows more than its own words (2026-12-11:
# a line-swallowing version lost whole lists of matematyka without a word).
INTRO_END = re.compile(r'^(.*?\ba ponadto)(:?)\s*(.*)$')
INTRO_MAX = 160
# Lines on one baseline closer than this (pt) are one line split by the extractor at a wide
# justified gap (podstawa_pdf.CELL_GAP).
SAME_ROW = 2.0
ROMAN = ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X']


def roman(n):
    """1 -> "I" … 89 -> "LXXXIX"."""
    tens = ['', 'X', 'XX', 'XXX', 'XL', 'L', 'LX', 'LXX', 'LXXX']
    return tens[n // 10] + ROMAN[n % 10]


def rows(lines):
    """Rejoin the pieces of one printed line (same page, same baseline) in x order."""
    out = []
    for ln in lines:
        prev = out[-1] if out else None
        if prev and prev.page == ln.page and abs(prev.y0 - ln.y0) <= SAME_ROW and ln.x0 > prev.x1:
            prev.text = f'{prev.text} {ln.text}'
            prev.x1 = ln.x1
            prev.math = prev.math or ln.math
        else:
            out.append(ln)
    return out


def one_column(lines, log, sections, prefix='', first_dzial=1):
    """Requirements of one part. `sections` collects its headings ({'code', 'title'}), `log`
    anything the parser cannot place - to be read. `first_dzial` (stage 4c, 2026-12-11): the
    number of the part's first dział - an amendment's new wording of one dział (2025/1052: "IX.
    Wychowanie fizyczne." of the old edukacja wczesnoszkolna)."""
    first = len(sections)
    lines = rows(lines)
    left = {}
    for ln in lines:
        left[ln.page] = min(left.get(ln.page, ln.x0), ln.x0)
    reqs = []
    section, sub, nsec, nsub = None, None, first_dzial - 1, 0
    scope = prefix
    item = None
    title = None  # the heading whose title is still being read: [section entry]
    whole = False  # the heading ended with "Uczeń:" - an unnumbered requirement may follow
    margins, row = {}, 0
    # Item margins per row (between headings) and page, from numbered lines (as two_columns).
    marks = []
    for ln in lines:
        # Any dział or subsection pattern opens a row here: the order guards come in the second
        # pass, and a row too many only groups the margins more finely.
        at_left = ln.x0 <= left[ln.page] + parse.ITEM_INDENT
        if (
            DZIAL.match(ln.text)
            or JOINT.match(ln.text)
            or (SUB.match(ln.text) and at_left)
            or SCOPE_ZP.match(ln.text)
            or SCOPE_ZR.match(ln.text)
        ):
            row += 1
        marks.append(row)
        if parse.ITEM.match(ln.text):
            k = (row, ln.page)
            margins[k] = min(margins.get(k, ln.x0), ln.x0)
    intro = None  # the zakres rozszerzony's intro sentence, still being read
    after_intro = False  # it ended with "a ponadto" at a line's end: items or a requirement next

    def whole_req(text, ln):
        code = f'{scope}{section}.{sub}' if sub else f'{scope}{section}'
        r = parse.Req(code, 0, (scope, section, sub, 'whole'), [text], ln.page, list(ln.notes))
        r.math = ln.math
        reqs.append(r)
        return r

    def read_intro(ln):
        """Advance the intro by `intro`'s words: None when it is complete."""
        nonlocal intro, after_intro, item
        m = INTRO_END.match(intro)
        if not m:
            if len(intro) > INTRO_MAX:
                log.append(f'p{ln.page} zakres rozszerzony intro without "a ponadto": {intro}')
                intro = None
            return
        colon, rest = m.group(2), m.group(3)
        intro = None
        if rest:
            item = whole_req(rest, ln)
        elif not colon:
            after_intro = True

    for ln, row in zip(lines, marks):
        t = ln.text
        if intro is not None and not (DZIAL.match(t) or SCOPE_ZP.match(t) or SCOPE_ZR.match(t)):
            intro = f'{intro} {t}'
            read_intro(ln)
            continue
        m = DZIAL.match(t)
        if m and _is_dzial(t, nsec):
            # The dział before may end in a sentence of its own, with no item to close its title
            # (język obcy nowożytny XIV, stage 3b).
            if title:
                _close(title)
            nsec += 1
            section, sub, nsub, scope, item = m.group(1), None, 0, prefix, None
            title = {'code': f'{prefix}{section}', 'title': m.group(2), 'at': len(reqs), 'page': ln.page}
            sections.append(title)
            whole = t.endswith('Uczeń:')
            if whole:
                title = _close(title)
            continue
        m = JOINT.match(t)
        if m:
            section, sub, nsub, item = m.group(1).replace(' ', ''), None, 0, None
            title = title and _close(title)
            # Titled with the działy's own titles ("Rozumienie … + Programowanie …"): the printed
            # "Zakres rozszerzony" alone would not tell the model what the block is about.
            named = [s['title'] for p in section.split('+') for s in sections if s['code'] == f'{prefix}{p}']
            sections.append({'code': f'{prefix}{section}', 'title': ' + '.join(named) or m.group(2)})
            scope, whole = 'ZR ', False
            intro = m.group(3).strip()
            read_intro(ln)
            continue
        m = SUB.match(t)
        if m and section and _is_sub(ln, left, nsub):
            nsub += 1
            sub, item = int(m.group(1)), None
            if title:
                title = _close(title)
            title = {'code': f'{prefix}{section}.{sub}', 'title': m.group(2), 'at': len(reqs), 'page': ln.page}
            sections.append(title)
            whole = t.endswith('Uczeń:')
            if whole:
                title = _close(title)
            continue
        m = SCOPE_ZP.match(t)
        if m:
            scope, item, whole, after_intro = prefix, None, False, False
            title = title and _close(title)
            if m.group(1):
                item = whole_req(m.group(1), ln)
            continue
        m = SCOPE_ZR.match(t)
        if m:
            scope, item, whole, after_intro = 'ZR ', None, False, False
            title = title and _close(title)
            intro = m.group(1).strip()
            read_intro(ln)
            continue
        m = parse.ITEM.match(t)
        if after_intro:
            after_intro = False
            if not m:
                item = whole_req(t, ln)
                continue
        if m and ln.x0 <= margins.get((row, ln.page), ln.x0) + parse.ITEM_INDENT:
            if section is None:
                log.append(f'p{ln.page} item before any dział: {t}')
                continue
            title = title and _close(title)
            n = int(m.group(1))
            code = f'{scope}{section}.{sub}.{n}' if sub else f'{scope}{section}.{n}'
            item = parse.Req(code, n, (scope, section, sub), [m.group(2)], ln.page, list(ln.notes), _lead(sections, section, sub, prefix))
            item.math = ln.math
            reqs.append(item)
            whole = False
            continue
        if item is not None:
            item.lines.append(t)
            item.notes += ln.notes
            item.math = item.math or ln.math
            continue
        if title is not None:
            # As an item's lines (stage 4c fix, 2026-12-11): a compound's repeated hyphen joins -
            # the old edukacja wczesnoszkolna X.11, a heading that is a requirement itself, read
            # "informacyjno- -komunikacyjnych".
            title['title'] = parse.join([title['title'], t])
            if t.endswith('Uczeń:'):
                title = _close(title)
                whole = True
            continue
        if whole and section:
            # A heading with one unnumbered requirement: it takes the heading's own code.
            code = f'{scope}{section}.{sub}' if sub else f'{scope}{section}'
            item = parse.Req(code, 0, (scope, section, sub, 'whole'), [t], ln.page, list(ln.notes))
            item.math = ln.math
            reqs.append(item)
            whole = False
            continue
        log.append(f'p{ln.page} line outside an item: {t}')
    if title:
        _close(title)
    # A heading that is a requirement itself (`OWN`) takes its place in the order, after the
    # requirements read before the heading.
    for s in reversed(sections[first:]):
        at, page = s.pop('at', len(reqs)), s.pop('page', 0)
        raw = s.pop('raw', '')
        if 'own' not in s and _alone(s, raw, reqs):
            # Stage 4c (2026-12-11): a subsection printed as a sentence of its own with no list
            # and no "Uczeń" to start it - "6. Wymienia nazwy epok w dziejach muzyki (…) oraz
            # potrafi wskazać kompozytorów reprezentatywnych dla nich." (muzyka SP II.6), "7. W
            # zakresie przetwarzania tekstu uczeń nazywa …." (edukacja wczesnoszkolna X.7). Left a
            # title alone it could not be tagged on a lesson: the sentence, whole, is its
            # requirement, under the dział.
            s['own'], s['title'] = raw, ''
        if 'own' not in s:
            continue
        own = s.pop('own')
        scope, rest = ('ZR ', s['code'][3:]) if s['code'].startswith('ZR ') else ('', s['code'])
        dzial, _, n = rest.partition('.')
        reqs.insert(at, parse.Req(s['code'], 0, (scope, dzial, int(n) if n else None, 'whole'), [own], page))
        if s['title']:
            continue
        if n:
            sections.remove(s)
        else:
            # A dział is printed as the sentence alone (język obcy nowożytny "XIV. Uczeń posiada
            # świadomość językową …."): its heading keeps it as its title.
            s['title'] = parse.heading_title(f'Uczeń {own}')
    return reqs


# "Chemia wokół nas. Uczeń wyszukuje, porządkuje, porównuje i prezentuje informacje:" - a title
# and the lead-in its items continue. The lead-in keeps its colon (stage 3b, 2026-12-11): it is
# printed, and without it a list reads as one sentence - "… (w nawiasach podano nazwiska
# choreografów) Sylfida …" (historia tańca VI.1), "… w standardowej odmianie języka reaguje na
# polecenia" (język obcy nowożytny II.1).
LEAD = re.compile(r'^(.*?)\.\s+Uczeń\s+(\S.*?):$')


# A heading that is a requirement itself (2026-12-11): "1. Uczeń wykorzystuje w praktyce
# wykonawczej wiedzę uzyskaną na poprzednich etapach edukacyjnych." (muzyka I.1), "1. Filozofia
# starożytna. Uczeń opanowuje wszystkie treści … w zakresie podstawowym." (filozofia ZR II.1) - no
# list follows, the sentence ends with a period, not "Uczeń:". Kept as a title alone, it could not
# be tagged on a lesson. It takes the heading's code, as an unnumbered requirement does; a heading
# left without a title of its own is no heading (muzyka I.1 sits under I).
OWN = re.compile(r'^(?:(.*?)\.\s+)?Uczeń\s+(\S.*\.)$')


# A heading printed as its lead-in alone (stage 3b, język obcy nowożytny: "I. Uczeń posługuje się
# … zasobem środków językowych …, umożliwiającym realizację pozostałych wymagań ogólnych
# w zakresie tematów:" + "1) człowiek (np. …);") - the sentence is its title, and its items
# continue it, so each item reads whole.
LEAD_ONLY = re.compile(r'^Uczeń\s+(\S.*?):$')


def _close(title):
    # Stage 4c (2026-12-11): the title as printed, for a subsection that turns out a requirement
    # itself (`one_column`'s last pass).
    title['raw'] = title['title']
    if title['title'] == 'Uczeń:':
        # "8. Uczeń:" and its list (the old edukacja wczesnoszkolna X.8): the items read on from
        # it, as from LEAD_ONLY's lead-in; the heading keeps the word as its title.
        title['title'] = 'Uczeń'
        return None
    m = LEAD.match(title['title'])
    if m:
        title['title'], title['lead'] = m.group(1), f'{m.group(2)}:'
        return None
    m = LEAD_ONLY.match(title['title'])
    if m:
        title['title'], title['lead'] = title['title'][:-1], f'{m.group(1)}:'
        return None
    m = OWN.match(title['title'])
    if m:
        title['title'], title['own'] = m.group(1) or '', m.group(2)
    else:
        title['title'] = parse.heading_title(title['title'])
    return None


def _alone(s, raw, reqs):
    """A subsection (`I.6`, not a dział) whose sentence ends with a period and that no
    requirement sits at or below."""
    code = s['code']
    return (
        '.' in code.removeprefix('ZR ')
        and raw.endswith('.')
        and not any(r.code == code or r.code.startswith(f'{code}.') for r in reqs)
    )


def _lead(sections, section, sub, prefix):
    """The lead-in of the heading an item sits under, if any."""
    code = f'{prefix}{section}.{sub}' if sub else f'{prefix}{section}'
    return next((s.get('lead', '') for s in sections if s['code'] == code), '')


def _is_dzial(text, nsec):
    m = DZIAL.match(text)
    return bool(m) and m.group(1) == roman(nsec + 1)


def _is_sub(ln, left, nsub):
    m = SUB.match(ln.text)
    return bool(m) and int(m.group(1)) == nsub + 1 and ln.x0 <= left[ln.page] + parse.ITEM_INDENT
