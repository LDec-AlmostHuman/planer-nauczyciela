"""Phase 25 B3 (2026-12-12, the user: "Yes, for the assistant"): a podstawa's reading lists -
polski's "Lektura obowiązkowa" and "Przykładowe lektury uzupełniające", kaszubski's "Lista
lektur", łacina's "Kanon tekstów", etyka's and filozofia's - word for word, as the requirements.

A list is a part of pages cut at its own markers, as a requirement part, from its first heading
on. Its headings are named in the spec (podstawa_docs_lektury), in their printed order: which line
opens a group cannot be told from the page alone ("Proponowane dzieła teatralne i filmowe:" stands
where an item would). Under a heading come items "1) …", each with its indented following lines,
and the group's note - the lines before its first item, or after its last one, that are not
indented ("Utwory określone dla zakresu podstawowego, a ponadto:", łacina's "Kanon tekstów
zawiera …"). A paragraph set where a heading would be - kaszubski's "Poezja – wybór wierszy
następujących poetów: …", polski BS's "Lektura uzupełniająca do wyboru przez nauczyciela …" - is
a group of its own whose note is the whole paragraph, numbered lines and all (`paragraph`).

Polski LO's "Lektura obowiązkowa" is a table: zakres podstawowy on the left, the zakres
rozszerzony's additions on the right, under headings across both. Each column is read as a list of
its own, with the headings in both.

Codes: groups L1, L2 … in the document's order, items L1.1 …; a group of the zakres rozszerzony
(polski's right-hand column, łacina's kanon) "ZR L1", "ZR L1.1", as its requirements - a class
in zakres podstawowy does not see them. A heading over further headings ("Przykładowe lektury
uzupełniające" over "Utwory do XIX w. …") is no group of its own but its groups' `list`.

Checks, as for the requirements: the numbers run 1, 2, 3 … in each group; every item stands whole
in pdftotext's crop of its pages; every word of the part is in an item, a heading or a note
(podstawa_cover); where ISAP's HTML holds the act, every item is looked up in it (reported).
"""
import re

import podstawa_cover as cover
import podstawa_parse as parse
import podstawa_pdf as pdf

ITEM = re.compile(r'(\d+)\)(?:\s+(.*))?$')
# A following line indented this much more than its item's number continues it.
INDENT = 6.0


def head(text, obligatory=False, level=1, paragraph=False):
    """A heading of a list, as printed. `level` 2: under the last level-1 heading. `paragraph`:
    a paragraph standing as a group of its own, named by its first line (ending "…": its
    opening words)."""
    return dict(text=text, obligatory=obligatory, level=level, paragraph=paragraph)


def title(text):
    """A heading as stored: without the colon that opens its list."""
    return text[:-1].rstrip() if text.endswith(':') else text


def groups_of(heads):
    """The headings that open a group: those not followed by one of a deeper level."""
    return [h for i, h in enumerate(heads) if not (i + 1 < len(heads) and heads[i + 1]['level'] > h['level'])]


def _heading(lines, i, text):
    """The number of lines from `i` that print the heading `text` (it may wrap), or 0."""
    acc = ''
    for j in range(i, min(i + 3, len(lines))):
        acc = f'{acc} {lines[j].text}'.strip()
        if acc == text:
            return j - i + 1
        if not text.startswith(acc + ' '):
            return 0
    return 0


def read(lines, heads, prefix, first, soft, skip, log):
    """Groups of one column or one-column part: `first` the number of its first group."""
    numbers = {id(h): first + k for k, h in enumerate(groups_of(heads))}
    out, want, top, g, item, i = [], list(heads), None, None, None, 0
    while i < len(lines):
        ln = lines[i]
        if want and want[0]['paragraph'] and parse.is_marker(ln.text, want[0]['text']):
            # Its first line stays the first line of its note.
            h = want.pop(0)
            g = dict(code=f"{prefix}L{numbers[id(h)]}", list=top if h['level'] > 1 else None, title=None,
                     obligatory=h['obligatory'], note=[], items=[], after=[], paragraph=True)
            out.append(g)
            item = None
        n = _heading(lines, i, want[0]['text']) if want and not want[0]['paragraph'] else 0
        if n:
            h = want.pop(0)
            if h['level'] == 1:
                top = title(h['text'])
            if id(h) in numbers:
                code = f"{prefix}L{numbers[id(h)]}"
                g = dict(code=code, list=top, title=title(h['text']) if h['level'] > 1 else None,
                         obligatory=h['obligatory'], note=[], items=[], after=[], paragraph=False)
                out.append(g)
            else:
                g = None
            item = None
            i += n
            continue
        i += 1
        if ln.text in skip:
            continue
        if g is None:
            log.append(f'{prefix}line outside a group: {ln.text[:60]!r}')
            continue
        if g['paragraph']:
            g['note'].append(ln.text)
            continue
        m = ITEM.match(ln.text)
        if m and (item is None or not item['open']):
            number = int(m.group(1))
            if number != len(g['items']) + 1:
                log.append(f"{g['code']}: item {number} after {len(g['items'])}")
            item = dict(number=number, x0=ln.x0, lines=[m.group(2)] if m.group(2) else [], open=True)
            g['items'].append(item)
            item['open'] = not item['lines']
            continue
        # A following line: indented, or after an item not closed by ";" or "." (a wrapped
        # heading-less line), or the first line of an item whose number stands alone.
        if item and (ln.x0 > item['x0'] + INDENT or item['open'] or not re.search(r'[;.]$', item['lines'][-1])):
            item['lines'].append(ln.text)
            item['open'] = False
            continue
        (g['after'] if g['items'] else g['note']).append(ln.text)
        item = None
    for h in want:
        log.append(f"{prefix}heading not found: {h['text'][:60]!r}")
    for g in out:
        g.pop('paragraph')
        g['items'] = [dict(code=f"{g['code']}.{it['number']}", text=parse.join(it['lines'], soft)) for it in g['items']]
        note = [t for t in (parse.join(g.pop('note'), soft), parse.join(g.pop('after'), soft)) if t]
        g['note'] = ' '.join(note) or None
        if not g['items'] and not g['note']:
            log.append(f"{g['code']}: a group with neither items nor a note")
    return out


def part_groups(d, part, first, tools, log):
    """The groups of one part of pages, numbered from `first`, and how many numbers it took."""
    f = part.get('pdf', d['pdf'])
    a, _ = part['pages']
    starts, ends = part['starts'], set(part['ends'])
    skip = set(part.get('skip', ()))
    soft = part.get('soft', False)
    columns = part.get('columns')
    extracts, crop_key = tools['extracts'], tools['crop_key']
    path, whole, _ = extracts(dict(pdf=f, pages=part['pages'], boundary=tools['page_w']), layout=True)
    if columns:
        _, left, right = extracts(dict(pdf=f, pages=part['pages'], boundary=columns))
        pages = pdf.classify(pdf.read(path, a), columns)
        lines = parse.region(pdf.flat(pages), starts, ends, True)
        zp = read([x for x in lines if x.kind in ('left', 'span')], part['heads'], '', first, soft, skip, log)
        zr = read([x for x in lines if x.kind in ('right', 'span')], part['heads'], 'ZR ', first, soft, skip, log)
        found = [(g, left) for g in zp] + [(g, right) for g in zr]
    else:
        lines = parse.region(pdf.flat(pdf.read(path, a)), starts, ends, True)
        found = [(g, whole) for g in read(lines, part['heads'], part.get('prefix', ''), first, soft, skip, log)]
    for g, crop in found:
        key = crop_key(crop)
        for it in g['items']:
            if crop_key(it['text']) not in key:
                log.append(f"{it['code']} not found whole in its cropped extract")
    parsed = [it['text'] for g, _ in found for it in g['items']]
    parsed += [g['note'] or '' for g, _ in found] + [h['text'] for h in part['heads']] + list(skip)
    # The cut keeps its first line - the first heading, as the reader's region does.
    left_words = cover.uncovered(whole, starts, ends, parsed, pdf.DROPPED, soft, True)
    if left_words:
        log.append(f'p{part["pages"][0]}-{part["pages"][1]} {sum(left_words.values())} words of the list not in the data: '
                   f'{dict(left_words.most_common(25))}')
    # Two columns: the zakres podstawowy's groups first, then the zakres rozszerzony's.
    return [g for g, _ in found], len(groups_of(part['heads']))


def build(d, spec, tools, log):
    """All lists of a document (`spec`: its parts and catalog links), [] when it has none.
    `tools`: the build's `extracts`, `crop_key`, `page_w` and `isap` - the text of the document's
    ISAP section, normalised as `isap_norm`, or None."""
    out, first = [], 1
    for part in spec.get('parts', ()):
        groups, n = part_groups(d, part, first, tools, log)
        out += groups
        first += n
    for code, catalog in spec.get('catalog', {}).items():
        it = next((it for g in out for it in g['items'] if it['code'] == code), None)
        if it is None:
            log.append(f'catalog {catalog}: no item {code}')
        else:
            it['catalog'] = catalog
    items = [it for g in out for it in g['items']]
    if out:
        zr = sum(1 for it in items if it['code'].startswith('ZR '))
        print(f"  readings: {len(out)} groups, {len(items)} items ({zr} zakres rozszerzony), "
              f"{sum(len(g['items']) for g in out if g['obligatory'])} obligatory")
        if tools.get('isap') is not None:
            sec, norm = tools['isap'], tools['isap_norm']
            differ = [it['code'] for it in items if norm(it['text']) not in sec]
            print(f'  readings ISAP: {len(items) - len(differ)} identical, {len(differ)} not found: {" ".join(differ)}')
    return [dict(code=g['code'], list=g['list'], **({'title': g['title']} if g['title'] else {}),
                 obligatory=g['obligatory'], **({'note': g['note']} if g['note'] else {}), items=g['items'])
            for g in out]
