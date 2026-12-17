"""Phase 25 stage 4b (2026-12-11): edukacja wczesnoszkolna of the 2026 primary podstawa (Dz.U.
2026 poz. 378 Zał. 2, classes I-III) - three levels where the other texts have two:

    1. Edukacja językowa – polonistyczna:          an area: heading "1"
    1) komunikacja – uczeń:                        its part: heading "1.1"
    a) rozumie komunikaty werbalne i …,           a requirement: "1.1.a"

A letter's continuation lines hang further in than the letter; areas and parts are numbered in
order, which tells a part ("2)") from anything else. An area's own document (a subject taught on
its own in classes I-III: a language, WF, etyka) keeps only its area - the other areas' words
come back as `skipped`, for the coverage check. The closing doświadczenia edukacyjne are read by
podstawa_de, as every subject's are.

Phase 25 B7 (2026-12-12): Zał. 3 of the same act (pupils with a moderate or severe intellectual
disability) is printed the same way, but an area whose own title ends with "uczeń:" has no parts -
its numbered points are the requirements:

    5. Edukacja artystyczna – uczeń:               an area: heading "5"
    1) wyraża emocje i rozumienie świata …         a requirement: "5.1"
"""
import re

import podstawa_onecol as onecol
import podstawa_parse as parse

AREA = re.compile(r'^(\d+)\.\s+(\S.*):$')
PART = re.compile(r'^(\d+)\)\s+(\S.*)$')
LETTER = re.compile(r'^([a-z])\)\s+(\S.*)$')
PUPIL = re.compile(r'\s+–\s+uczeń:$')
# B7: an area naming the pupil itself - "Porozumiewanie się. Uczeń:", "Wychowanie fizyczne – uczeń:".
DIRECT = re.compile(r'(?:\s+–\s+uczeń|\.\s+Uczeń)$')


def read(lines, log, sections, areas=None):
    """Requirements of the part and the words left out; `areas`: the area numbers kept."""
    reqs, skipped = [], []
    area = part = item = title = None
    nareas = nparts = 0
    keep = direct = False
    for ln in onecol.rows(lines):
        t = ln.text
        m = AREA.match(t)
        if m and int(m.group(1)) == nareas + 1:
            nareas, nparts = nareas + 1, 0
            area, part, item, title = m.group(1), None, None, None
            keep = areas is None or nareas in areas
            direct = bool(DIRECT.search(m.group(2)))
            if keep:
                sections.append({'code': area, 'title': DIRECT.sub('', m.group(2))})
            else:
                skipped.append(t)
            continue
        m = PART.match(t)
        if m and direct and int(m.group(1)) == nparts + 1:
            nparts += 1
            item = parse.Req(f'{area}.{nparts}', nparts, ('', area, ''), [m.group(2)], ln.page, list(ln.notes), soft=True)
            (reqs.append(item) if keep else skipped.append(t))
            continue
        if m and area and not direct and int(m.group(1)) == nparts + 1:
            nparts += 1
            part, item = m.group(1), None
            title = {'code': f'{area}.{part}', 'title': m.group(2)}
            (sections.append(title) if keep else skipped.append(t))
            if PUPIL.search(t):
                title['title'], title = PUPIL.sub('', title['title']), None
            continue
        m = LETTER.match(t)
        if title is not None and not m:
            # A part's title running on to the next line.
            title['title'] = parse.join([title['title'], t], soft=True)
            if not keep:
                skipped.append(t)
            if PUPIL.search(title['title']):
                title['title'], title = PUPIL.sub('', title['title']), None
            continue
        title = None
        if m and part:
            n = ord(m.group(1)) - ord('a') + 1
            item = parse.Req(f'{area}.{part}.{m.group(1)}', n, ('', area, part), [m.group(2)], ln.page, list(ln.notes), soft=True)
            (reqs.append(item) if keep else skipped.append(t))
            continue
        if item is not None:
            item.lines.append(t)
            item.notes += ln.notes
            if not keep:
                skipped.append(t)
            continue
        log.append(f'p{ln.page} line outside an item: {t}')
    return reqs, skipped
