"""Phase 25 stage 3 (2026-12-11): requirements of the podstawy written in 2025-2026 - edukacja
obywatelska (Dz.U. 2025 poz. 382), wychowanie fizyczne (2025 poz. 1035), edukacja zdrowotna and
edukacja zdrowotna - zdrowie seksualne (2026 poz. 947):

    Dział I. Ja i społeczeństwo                 a dział (EO, WF; EZ prints "I. Wartości i postawy.")
    Pytanie wiodące: Co to znaczy być …?        its leading question: kept in its heading's title
    Wymagania szczegółowe … Uczeń: / Uczeń:     the list's header
    1) wyjaśnia, czym jest patriotyzm; …  X  X  an item (EO and WF print a table: see below)
    Wymagania fakultatywne (…). Uczeń:          optional requirements, numbered from 1 again -
    Wymagania do wyboru. Uczeń:                 coded I.F.1 under the heading I.F
    W pierwszym roku nauczania uczeń:           zdrowie seksualne: its lists by year, as działy

EO and WF print the requirements in a table whose right-hand columns mark with an X the aims
(cele kształcenia) and skills each one serves. Those columns are not read: the aims are not
stored for any subject. The column heads ("Cele", "Umiejętności", their numbers) and the marks
come back as `skipped`, for the coverage check.

A `block` ends the list: prose with numbered lists - EO's civic actions and group project, EZ's
educational experiences. Which paragraph is a requirement of its own ('whole', coded with its
heading), a list's lead-in ('lead') or a heading's title ('title') is configured in podstawa_docs
by the words it opens with; each must be found once.
"""
import re

import podstawa_onecol as onecol
import podstawa_parse as parse

DZIAL = re.compile(r'^(Dział )?([IVXL]+)\.\s+(\S.*)$')
YEAR = re.compile(r'^W (pierwszym|drugim|trzecim|czwartym) roku nauczania uczeń:$')
YEARS = ['pierwszym', 'drugim', 'trzecim', 'czwartym']
QUESTION = 'Pytanie wiodące:'
HEADERS = {
    'Uczeń:',
    'Wymagania szczegółowe',
    'dotyczące wiedzy i umiejętności.',
    'dotyczące wiedzy i umiejętności. Uczeń:',
    'Wymagania szczegółowe dotyczące wiedzy i umiejętności. Uczeń:',
}
OPTIONAL = re.compile(r'^Wymagania (fakultatywne|do wyboru)\b')
# A dział that is one requirement (WF SP 2026, stage 4a fix 2026-12-11: "4. Taniec." + its
# question + "Uczeń wykonuje dowolny układ taneczny przy muzyce, …") - no list follows the
# question, the sentence names what the pupil does. It takes the dział's code, as
# podstawa_onecol.OWN does; kept in the title it could not be tagged on a lesson.
OWN = re.compile(r'^Uczeń\s+(?!:)(\S.*)$')
# A cell of the marks columns, or a run of them the reader kept as one line.
MARK = re.compile(r'^(?:X|\d|Cele|Umiejętności)(?: (?:X|\d))*$')
# Marks closer to their text than the reader's cell gap (WF: 7 pt) end its line; stage 4c
# (2026-12-11): or a column head beside a list's header (WF SP 2025: "Uczeń: Umiejętności").
TRAILING_MARKS = re.compile(r'(?: (?:X|Cele|Umiejętności))+$')


def _marks(lines, marks_x, skipped):
    """The lines without the marks columns: their cells, and marks that close a text line."""
    kept = []
    for ln in lines:
        if marks_x is None:
            kept.append(ln)
        elif ln.x0 >= marks_x and MARK.match(ln.text):
            skipped.append(ln.text)
        else:
            if ln.x1 >= marks_x and TRAILING_MARKS.search(ln.text):
                skipped.append(TRAILING_MARKS.search(ln.text).group(0))
                ln.text = TRAILING_MARKS.sub('', ln.text)
            kept.append(ln)
    return kept


def read(lines, log, sections, marks_x=None, block=None):
    """Requirements of one part, and the words it skipped (column heads, marks, "Dział").
    `marks_x`: where the marks columns begin (pt)."""
    skipped = []
    lines = onecol.rows(_marks(lines, marks_x, skipped))
    # Item margins per page, the block's apart: on EO's p12 its list hangs further in than the
    # table's, on EZ's p7 less far than the optional requirements'.
    margin, in_block = {}, False
    for ln in lines:
        in_block = in_block or bool(block and parse.is_marker(ln.text, block['opens']))
        if parse.ITEM.match(ln.text):
            k = (in_block, ln.page)
            margin[k] = min(margin.get(k, ln.x0), ln.x0)
    reqs = []
    section, sub, nsec = None, None, 0
    item = None
    heading = None  # the dział heading whose question is still being read
    wrapped = None  # stage 4a: the dział heading whose title runs on to the next line
    optional = None  # the optional list's header, still being read
    run = None  # the block's prose runs and item groups, in order
    after_header = False  # stage 4c: "Uczeń:" read, no item yet - a dział's own requirement may follow

    def left(ln):
        return margin.get((run is not None, ln.page), ln.x0)

    def is_item(ln):
        return parse.ITEM.match(ln.text) and ln.x0 <= left(ln) + parse.ITEM_INDENT

    for ln in lines:
        t = ln.text
        if block and parse.is_marker(t, block['opens']):
            sections.append({'code': block['code'], 'title': block['title']})
            run = [] if block.get('heading') else [('prose', [t], ln)]
            continue
        if run is not None:
            m = parse.ITEM.match(t)
            if is_item(ln):
                run.append(('item', int(m.group(1)), [m.group(2)], ln))
            elif run and run[-1][0] == 'item' and ln.x0 > left(ln) + parse.ITEM_INDENT:
                run[-1][2].append(t)
                run[-1][3].notes += ln.notes
            elif run and run[-1][0] == 'prose':
                run[-1][1].append(t)
            else:
                run.append(('prose', [t], ln))
            continue
        m = DZIAL.match(t)
        y = YEAR.match(t)
        if (m and m.group(2) == onecol.roman(nsec + 1)) or (y and YEARS.index(y.group(1)) == nsec):
            nsec += 1
            section, sub, item, optional = onecol.roman(nsec), None, None, None
            if m and m.group(1):
                skipped.append('Dział')
            title = parse.heading_title(m.group(3)) if m else t[: -len(' uczeń:')]
            heading = {'code': section, 'title': title}
            sections.append(heading)
            # Geografia SP 2026: "5. Przyrodnicze, … – na wybranych" / "przykładach. Uczeń:".
            wrapped = heading if not re.search(r'[.:?]$', t) else None
            continue
        if wrapped and not (t in HEADERS or is_item(ln) or OPTIONAL.match(t) or t.startswith(QUESTION)):
            wrapped['title'] = parse.heading_title(parse.join([wrapped['title'], t], soft=True))
            if re.search(r'[.:?]$', t):
                wrapped = None
            continue
        wrapped = None
        if heading and t.startswith(QUESTION):
            heading['title'] = f"{heading['title']}. {t}"
            continue
        if heading and QUESTION in heading['title'] and not (t in HEADERS or is_item(ln) or OPTIONAL.match(t)):
            own = OWN.match(t)
            if own and heading['title'].endswith('?'):
                item = parse.Req(section, 0, ('', section, 'whole'), [own.group(1)], ln.page, list(ln.notes), soft=True)
                reqs.append(item)
                heading = None
                continue
            heading['title'] = parse.join([heading['title'], t], soft=True)
            continue
        heading = None
        if t in HEADERS:
            skipped.append(t)
            after_header = t.endswith('Uczeń:')
            continue
        if OPTIONAL.match(t) or optional is not None:
            optional = t if optional is None else parse.join([optional, t], soft=True)
            if optional.endswith('Uczeń:'):
                sub, item = 'F', None
                sections.append({'code': f'{section}.F', 'title': parse.heading_title(optional)})
                optional = None
            continue
        m = parse.ITEM.match(t)
        if m and is_item(ln) and section:
            n = int(m.group(1))
            code = f'{section}.{sub}.{n}' if sub else f'{section}.{n}'
            item = parse.Req(code, n, ('', section, sub), [m.group(2)], ln.page, list(ln.notes), soft=True)
            reqs.append(item)
            after_header = False
            continue
        if item is not None:
            item.lines.append(t)
            item.notes += ln.notes
            continue
        if after_header and section:
            # Stage 4c (2026-12-11, WF SP 2025: "4. Taniec." … "Uczeń:" / "wykonuje dowolny
            # układ taneczny przy muzyce …"): a dział's one requirement, unnumbered after the
            # list's header - the dział's own, as OWN.
            item = parse.Req(section, 0, ('', section, 'whole'), [t], ln.page, list(ln.notes), soft=True)
            reqs.append(item)
            after_header = False
            continue
        log.append(f'p{ln.page} line outside an item: {t}')
    if optional is not None:
        log.append(f'optional header not closed: {optional}')
    if run is not None:
        reqs += _block(run, block, log, sections)
    elif block:
        log.append(f"block not found: {block['opens']}")
    return reqs, skipped


def _block(run, block, log, sections):
    """The block's requirements: each prose run split where a configured paragraph opens
    (`block['split']`: its first words, its heading's code and role); a heading's 'whole'
    paragraphs are its own requirement, a 'lead' opens the items after it, a 'title' names it."""
    starts = list(block['split'])
    order = [block['code']] + [s for s, _ in block.get('subsections', [])]
    heads = {block['code']: next(s for s in sections if s['code'] == block['code'])}
    for s, title in block.get('subsections', []):
        heads[s] = {'code': s, 'title': title}
        sections.append(heads[s])
    wholes, reqs, lead, sub = {}, [], '', None
    for entry in run:
        if entry[0] == 'item':
            _, n, lines, ln = entry
            if sub is None:
                log.append(f'block item before any lead-in: {lines[0]}')
                continue
            reqs.append(parse.Req(f'{sub}.{n}', n, ('', sub, 'block'), lines, ln.page, list(ln.notes), lead, soft=True))
            continue
        _, lines, ln = entry
        text = parse.join(lines, soft=True)
        cuts = sorted((text.find(e[0]), e) for e in starts if text.count(e[0]) == 1)
        if not cuts or cuts[0][0] != 0:
            log.append(f'block prose not configured: {text[:80]}')
            continue
        for i, (at, entry) in enumerate(cuts):
            starts.remove(entry)
            _, sub, role = entry
            piece = text[at: cuts[i + 1][0] if i + 1 < len(cuts) else len(text)].strip()
            if role == 'lead':
                # As a heading's lead-in (podstawa_onecol.LEAD): without its subject "Uczeń".
                lead = re.sub(r'^Uczeń\s+|\s+uczeń:$', '', piece)
                if heads[sub]['title'] is None:
                    # A list without a heading of its own (WF): its lead-in names it.
                    heads[sub]['title'] = piece.rstrip(':')
            elif role == 'title':
                heads[sub]['title'] = parse.heading_title(piece)
            else:
                whole = parse.Req(sub, 0, ('', sub, 'whole'), [], ln.page, soft=True)
                wholes.setdefault(sub, whole).lines.append(piece)
    for words, s, role in starts:
        log.append(f'block paragraph not found: {words} ({s} {role})')
    # Each heading's own requirement, then its items.
    return sorted(list(wholes.values()) + reqs, key=lambda r: (order.index(r.key[1]), r.number))
