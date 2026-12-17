"""Phase 25 stage 4a (2026-12-11): the "doświadczenia edukacyjne" closing each subject of the 2026
primary podstawa (Dz.U. 2026 poz. 378, poz. 958) - read without per-subject configuration, as
the 2025-2026 secondary texts' blocks are (podstawa_dzialy's `block`).

    W ramach zajęć … uczniowie zdobywają doświadczenia …   prose: the heading D's own requirement
    W przypadku klas IV–VI uczeń:                          a band: kept only in its band's document
    Nauczyciel wybiera … w każdym roku szkolnym:           a lead-in: the items after it continue it
    1) uczestniczy w wydarzeniu …                          an item ("a)" points stay in its text)
    1. Najbliższe otoczenie.                               edukacja obywatelska's działy: D.1, D.2 …
    1. Uczeń przynajmniej cztery razy w roku …          edukacja wczesnoszkolna's points (stage 4b):
    2. Uczeń przynajmniej raz w roku szkolnym:          a requirement D.1, or a lead-in whose
                                                           items D.2.1 … continue it
    Doświadczenia edukacyjne grupowe. Uczniowie:           a short sentence before a bare "Uczeń:"
                                                           names its list

The prose is read sentence by sentence: a sentence ending in ":" before an item opens a list;
any other sentence belongs to its heading's own requirement (pieces apart are checked one by
one, podstawa_build). A heading with more than one list gives each its own subsection (D.1, D.2,
…), one list numbers its items under the heading itself (D.1, D.2 …).
"""
import re

import podstawa_onecol as onecol
import podstawa_parse as parse

BAND = re.compile(r'^W przypadku klas (IV–VI|VII i VIII)\b')
# Kaszubski prints each band's reading list inside its experiences: not stored, as no reading
# list is (liceum's, polski's "Przykładowe teksty").
READINGS = re.compile(r'^Lista lektur\b')
NUM = re.compile(r'^(\d+)\.\s+(\S.*)$')
# Edukacja wczesnoszkolna (stage 4b, 2026-12-11): a numbered point that names the pupil is no
# heading title - "1. Uczeń przynajmniej cztery razy w roku szkolnym uczestniczy …" is a
# requirement, "2. Uczeń przynajmniej raz w roku szkolnym:" the lead-in of the items after it.
PUPIL_NUM = re.compile(r'^(\d+)\.\s+(Uczeń\s+\S.*)$')
SENTENCE = re.compile(r'(?<=[.;])\s+(?=[A-ZĄĆĘŁŃÓŚŹŻ„])')
BARE = re.compile(r'^(?:Uczeń|Uczniowie):$')
TITLE_MAX = 60
TITLE = 'Doświadczenia edukacyjne'


def _entries(lines, topics=False):
    """The part's items (with their continuation and lettered points) and prose runs, in order.
    `topics` (stage 4c, 2026-12-11): a numbered point "1. Plemiona słowiańskie." is a requirement
    with its wrapped lines, as a pupil's numbered point is - historia SP IV's "Treści dodatkowe"."""
    margin = {}
    for ln in lines:
        if parse.ITEM.match(ln.text):
            margin[ln.page] = min(margin.get(ln.page, ln.x0), ln.x0)
    out, last = [], None
    for ln in lines:
        m = parse.ITEM.match(ln.text)
        mg = margin.get(ln.page, last)
        if m and mg is not None and ln.x0 <= mg + parse.ITEM_INDENT:
            out.append(['item', int(m.group(1)), [m.group(2)], ln])
        elif PUPIL_NUM.match(ln.text) or (topics and NUM.match(ln.text)):
            p = PUPIL_NUM.match(ln.text) or NUM.match(ln.text)
            out.append(['pnum', int(p.group(1)), [p.group(2)], ln])
        elif out and out[-1][0] == 'pnum' and not NUM.match(ln.text) and ln.x0 > out[-1][3].x0 + 1:
            out[-1][2].append(ln.text)
        elif out and out[-1][0] == 'item' and mg is not None and ln.x0 > mg + parse.ITEM_INDENT:
            out[-1][2].append(ln.text)
            out[-1][3].notes += ln.notes
        elif NUM.match(ln.text) and (not out or out[-1][0] != 'prose' or out[-1][1][-1].endswith('.')):
            out.append(['num', NUM.match(ln.text), ln])
        elif out and out[-1][0] == 'prose':
            out[-1][1].append(ln.text)
        else:
            out.append(['prose', [ln.text], ln])
        last = margin.get(ln.page, last)
    return out


def _stream(entries, band, skipped):
    """Sentences, items and headings, the other bands' and the reading lists left out (into
    `skipped`)."""
    out, other, reading = [], False, False
    for e in entries:
        if e[0] == 'prose':
            for s in SENTENCE.split(parse.join(e[1], soft=True)):
                m = BAND.match(s)
                if m:
                    other, reading = band is not None and m.group(1) != band, False
                elif READINGS.match(s):
                    reading = True
                if other or reading:
                    skipped.append(s)
                else:
                    out.append(('sentence', s, e[2]))
            continue
        if e[0] in ('num', 'pnum'):
            other = reading = False
        if other or reading:
            skipped.append(parse.join(e[2], soft=True) if e[0] == 'item' else e[2].text)
        else:
            out.append(tuple(e))
    return out


def read(lines, log, sections, band=None, code='D', title=TITLE, topics=False):
    """Requirements of the part and the words of other bands it left out. `band`: the
    document's ("IV–VI", "VII i VIII"), or None for a document of every class. `code` and
    `title`: its heading's - zdrowie seksualne's lists per class are read as these are
    ("Klasa IV" / "Uczeń:" / "1) …", or one sentence "Uczeń wymienia …")."""
    skipped = []
    stream = _stream(_entries(onecol.rows(lines), topics), band, skipped)
    heads = [{'code': code, 'title': title, 'whole': [], 'lists': []}]
    for i, e in enumerate(stream):
        head = heads[-1]
        if e[0] == 'num':
            m = e[1]
            heads.append({'code': f'{code}.{m.group(1)}', 'title': parse.heading_title(m.group(2)).rstrip('.'),
                          'whole': [], 'lists': [], 'n': int(m.group(1))})
            continue
        if e[0] == 'pnum':
            _, n, plines, ln = e
            said = parse.join(plines, soft=True)
            rest = re.sub(r'^Uczeń\s+', '', said)
            if said.endswith(':'):
                # The lead-in titles its point, as podstawa_onecol.LEAD_ONLY does.
                heads.append({'code': f'{code}.{n}', 'title': said[:-1], 'whole': [], 'n': n,
                              'lists': [{'lead': rest, 'title': None, 'items': []}]})
            else:
                # A requirement itself: coded by its number, under the heading before it.
                own = parse.Req(f'{code}.{n}', 0, ('', f'{code}.{n}', 'whole'), [rest], ln.page, list(ln.notes), soft=True)
                heads.append({'code': f'{code}.{n}', 'own': own, 'n': n})
            continue
        if e[0] == 'item':
            if not head['lists']:
                head['lists'].append({'lead': '', 'title': None, 'items': []})
            head['lists'][-1]['items'].append(e)
            continue
        s, ln = e[1], e[2]
        nxt = stream[i + 1] if i + 1 < len(stream) else None
        if s.endswith(':') and nxt and nxt[0] == 'item':
            named = None
            if BARE.match(s) and head['whole'] and len(head['whole'][-1][0]) <= TITLE_MAX:
                # "Doświadczenia edukacyjne grupowe. Uczniowie:" - the short sentence names the list.
                named = head['whole'].pop()
            lead = '' if BARE.match(s) else re.sub(r'^Uczeń\s+|\s+uczeń:$', '', s)
            head['lists'].append({'lead': lead, 'named': named, 'said': s, 'items': []})
            continue
        head['whole'].append((s, ln))
    nums = [h['n'] for h in heads if 'n' in h]
    if nums != list(range(1, len(nums) + 1)):
        log.append(f'experiences: headings numbered {nums}')
    reqs = []
    for head in heads:
        if 'own' in head:
            reqs.append(head['own'])
            continue
        sections.append({'code': head['code'], 'title': head['title']})
        many = len(head['lists']) > 1
        if not many:
            # One list: a sentence that would name it stays in the heading's own requirement.
            head['whole'] += [lst['named'] for lst in head['lists'] if lst.get('named')]
        if head['whole']:
            r = parse.Req(head['code'], 0, ('', head['code'], 'whole'), [], head['whole'][0][1].page, soft=True)
            r.lines = [s for s, _ in head['whole']]
            reqs.append(r)
        for k, lst in enumerate(head['lists'], 1):
            parent = f"{head['code']}.{k}" if many else head['code']
            if many:
                title = lst['named'][0].rstrip('.') if lst.get('named') else (lst.get('said') or TITLE).rstrip(':')
                sections.append({'code': parent, 'title': title})
            if lst.get('said') and not lst['lead']:
                skipped.append(lst['said'])
            for _, n, item_lines, ln in lst['items']:
                reqs.append(parse.Req(f'{parent}.{n}', n, ('', parent, 'block'), item_lines, ln.page, list(ln.notes), lst['lead'], soft=True))
    return reqs, skipped
