"""Phase 25 (2026-12-11): build data/podstawa/*.json from the official Dziennik Ustaw PDFs.

    python3 -I materials/build/podstawa_build.py [out-file …]     (all documents when none given)

For each document in podstawa_docs.py and podstawa_docs_<school>.py:
  1. word coordinates (`pdftotext -bbox-layout`) and, independently, each table column cropped
     on its own (`pdftotext -x -y -W -H`) - both in the office image without network, cached in
     materials/podstawa-zrodla/bbox/;
  2. the requirements, parsed from the coordinates (podstawa_pdf, podstawa_parse);
  3. checks - the build fails on any of them:
     - numbering 1, 2, 3 … in every subsection, codes unique, no page header inside a text,
       every text ending with ; . or : , and no line left unexplained by the parser;
     - every requirement found whole in its column's cropped extract (a second extraction that
       does not use the coordinates; bare item numbers are ignored, as the PDFs sometimes set
       them apart from their text);
  4. a comparison with ISAP's HTML of the original act (reported, not failed: an amended text
     differs on purpose - the walkthrough lists what differs);
  5. the JSON file.

The downloaded files are data: they are only read; scripts live here, not next to them, and run
with -I.
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import podstawa_arabic as arabic  # noqa: E402
import podstawa_cover as cover  # noqa: E402
import podstawa_de as de  # noqa: E402
import podstawa_docs  # noqa: E402
import podstawa_docs_amended  # noqa: E402
import podstawa_docs_lektury  # noqa: E402
# Stage 3c (2026-12-11): each school's documents in a module of their own.
import podstawa_docs_bs1  # noqa: E402
import podstawa_docs_bs2  # noqa: E402
import podstawa_docs_sp  # noqa: E402
import podstawa_docs_ew  # noqa: E402
import podstawa_docs_sp2017  # noqa: E402
import podstawa_docs_spec_sp  # noqa: E402

ALL_DOCS = podstawa_docs.DOCS + podstawa_docs_amended.DOCS + podstawa_docs_bs2.DOCS + podstawa_docs_bs1.DOCS + podstawa_docs_sp.DOCS + podstawa_docs_ew.DOCS + podstawa_docs_sp2017.DOCS + podstawa_docs_spec_sp.DOCS
import podstawa_glyphs as glyphs  # noqa: E402
import podstawa_dzialy as dzialy  # noqa: E402
import podstawa_ew as ew  # noqa: E402
import podstawa_lektury as lektury  # noqa: E402
import podstawa_onecol as onecol  # noqa: E402
import podstawa_parse as parse  # noqa: E402
import podstawa_pdf as pdf  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))
SRC = os.path.join(ROOT, 'materials', 'podstawa-zrodla')
OUT = os.path.join(ROOT, 'data', 'podstawa')
OFFICE = 'planer-office:dev'
PAGE_W, PAGE_H = 595.276, 841.89


def office(cmd):
    """Run poppler in the office image, offline, on the sources folder."""
    subprocess.run(
        ['docker', 'run', '--rm', '--network', 'none', '-v', f'{SRC}:/m:rw', '-w', '/m', OFFICE,
         'sh', '-c', cmd],
        check=True,
    )


def extracts(d, layout=False):
    """The coordinates of the pages, and the two columns cropped on their own. `layout` (one
    column, 2026-12-11): the crop in pdftotext's -layout mode, one printed line per text line -
    without it, a short wrapped line ("aplikacjami:") can come out ahead of its sentence."""
    a, b = d['pages']
    base = f"bbox/{d['pdf']}-p{a}-{b}"
    if not os.path.exists(os.path.join(SRC, base + '.html')):
        office(f"pdftotext -bbox-layout -f {a} -l {b} {d['pdf']}.pdf {base}.html")
    y, h, x = pdf.HEADER_Y, PAGE_H - pdf.HEADER_Y, d['boundary']
    # The crop files carry the boundary (2026-12-11: historia's columns meet at 293 pt, polski's
    # at 316 - a crop cached for one boundary must not serve another).
    mode, tag = ('-layout ', '-layout') if layout else ('', '')
    left, right = f'{base}-x{x:.0f}{tag}-left.txt', f'{base}-x{x:.0f}{tag}-right.txt'
    if not os.path.exists(os.path.join(SRC, right)):
        office(
            f"pdftotext {mode}-f {a} -l {b} -x 0 -y {y:.0f} -W {x:.0f} -H {h:.0f} {d['pdf']}.pdf {left} && "
            f"pdftotext {mode}-f {a} -l {b} -x {x:.0f} -y {y:.0f} -W {max(PAGE_W - x, 1):.0f} -H {h:.0f} {d['pdf']}.pdf {right}"
        )
    read = lambda p: open(os.path.join(SRC, p), encoding='utf-8').read()  # noqa: E731
    return os.path.join(SRC, base + '.html'), read(left), read(right)


BARE = re.compile(r'(?<!\S)\d{1,3}\)(?=\s|$)')


def flat_text(s):
    s = s.replace('﻿', ' ').replace('\f', ' ')
    return re.sub(r'\s+', ' ', BARE.sub(' ', s)).strip()


def crop_key(s):
    """Text for the crop check with the hyphens of compounds left out (2026-12-11): at a line
    break pdftotext writes "społecznogospodarcze" and "Środkowo- -Wschodniej", where the official
    text (ISAP) has "społeczno-gospodarcze" and "Środkowo-Wschodniej" as parse.join does. The
    check is about lines lost or misplaced; the wording is checked against ISAP."""
    s = re.sub(r'(?<=\w)- -(?=\w)', '-', flat_text(glyphs.fold(s)))
    # -layout crops (one column) keep a compound's line-end hyphen with its line break:
    # "propano-1,2,3- triolu".
    s = re.sub(r'(?<=\w)- (?=\w)', '-', s)
    return re.sub(r'(?<=\w)-(?=\w)', '', s)


def isap_norm(s):
    s = glyphs.fold(s).replace(' ', ' ').replace('–', '-').replace('—', '-')
    s = s.replace('„', '"').replace('”', '"').replace('’', "'")
    # Stage 4c (2026-12-11): the comparison is of words - a space before a stop or after an
    # opening quote is the print's (SP 2017: "Polskiej ;", "„ małej ojczyzny”", checked on the
    # page images) or ISAP's own after italics ("a cappella ,", "sacrum .").
    s = re.sub(r'\s+(?=[,;.:)])', '', s)
    s = re.sub(r'(?<=[("])\s+', '', s)
    return re.sub(r'\s+', ' ', s).strip()


def isap_section(spec):
    import html as h
    # Stage 3c (2026-12-11): an optional fourth text the section is searched after - branżowa II's
    # annex repeats the subject names of liceum's (`'wariant III.BS2.1'` opens its annex).
    name, start, end, *after = spec
    raw = open(os.path.join(SRC, 'isap-html', name), encoding='utf-8').read()
    # An exponent or index ("r<SUP>2</SUP>", "CaCO<SUB>3</SUB>") joins its word, as ours does.
    raw = re.sub(r'</?(?:SUP|SUB|sup|sub)>', '', raw)
    t = isap_norm(h.unescape(re.sub(r'<[^>]+>', ' ', raw)))
    # Stage 4c (2026-12-11): ISAP's own text of 2024/996 splits a word after its "j"
    # ("charakteryzuj e", "informacj e" - in the HTML as such); a lone "e" not opening a list.
    t = re.sub(r'(?<=[a-ząćęłńóśźż]j) ([eę])(?=[\s,;.:])', r'\1', t)
    a = t.find(start, t.find(after[0]) if after else 0)
    if a < 0 or (after and t.find(after[0]) < 0):
        raise ValueError(f'ISAP section not found: {start!r}')
    return t[a:t.find(end, a)]


def parts_of(d):
    """The parsed requirements of a document in reading order, each with the crop text it must
    be found in - its column of a ZP | ZR table, or its part of a one-column document (a zakres
    rozszerzony printed on its own is a part with the prefix `ZR `)."""
    log, sections, out = [], [], []
    if d['layout'] == 'two_columns':
        path, left, right = extracts(d)
        pages = pdf.classify(pdf.read(path, d['pages'][0]), d['boundary'])
        lines = parse.region(pdf.flat(pages), d['starts'], set(d['ends']))
        crops = {'left': left, 'right': right}
        out = [(r, crops[r.key[0]]) for r in parse.two_columns(lines, log, sections)]
    elif d['layout'] in ('one_column', 'dzialy'):
        for part in d['parts']:
            # One column: the whole page width is one crop (`boundary` at the page edge).
            # Stage 4c: a part may come from another act (`pdf`) - an amendment's new wording.
            path, whole, _ = extracts(dict(pdf=part.get('pdf', d['pdf']), pages=part['pages'], boundary=PAGE_W), layout=True)
            pages = pdf.read(path, part['pages'][0])
            keep = part.get('keep_start', False)
            lines = parse.region(pdf.flat(pages), part['starts'], set(part['ends']), keep)
            misprinted = []  # the words as printed, for the cover check
            for ln in lines:
                # Stage 4c (2026-12-11): a misprint the reader cannot take as printed, as it is
                # read - łaciński SP "II.W zakresie …", the dział number run into its title;
                # historia SP's dział XVIII printed "XVIIII.".
                for printed, read in part.get('misprints', {}).items():
                    if ln.text.startswith(printed):
                        ln.text = read + ln.text[len(printed):]
                        misprinted.append(printed)
            if part.get('quoted') and lines:
                # An amendment quotes the new wording: „IX. Wychowanie fizyczne. … przybór.”,
                lines[0].text = lines[0].text.removeprefix('„')
                lines[-1].text = re.sub(r'”[,;.]?$', '', lines[-1].text)
            first = len(sections)
            # Stage 4a: a part of its own layout - the doświadczenia edukacyjne (podstawa_de).
            layout = part.get('layout', d['layout'])
            # Edukacja wczesnoszkolna's areas are read in their own numbers (podstawa_ew).
            arabic_numbers = d.get('numbering') == 'arabic' and layout not in ('de', 'ew')
            # Stage 4a: the 2026 primary podstawa numbers its działy 1., 2. … (podstawa_arabic).
            if arabic_numbers:
                arabic.to_roman(lines)
            if layout == 'ew':
                reqs, skipped = ew.read(lines, log, sections, part.get('areas'))
            elif layout == 'de':
                reqs, skipped = de.read(lines, log, sections, part.get('band'), part.get('code', 'D'), part.get('title', de.TITLE),
                                        part.get('topics', False))
            elif layout == 'one_column':
                reqs, skipped = onecol.one_column(lines, log, sections, part.get('prefix', ''), part.get('first_dzial', 1)), []
            else:
                # The podstawy of 2025-2026 (stage 3): działy with a leading question.
                reqs, skipped = dzialy.read(lines, log, sections, d.get('marks_x'), part.get('block'))
            if arabic_numbers:
                arabic.codes_back(reqs, sections[first:])
            # Stage 4c (2026-12-11): a number the act prints twice (łaciński SP, dział I: two
            # items "2)" - ISAP's text has them too). The second takes the legislator's own way of
            # numbering a point between two others, "2a", outside the 1, 2, 3 … check.
            for code, second in part.get('twice', {}).items():
                same = [r for r in reqs if r.code == code]
                assert len(same) == 2, f'{code} printed {len(same)} times, not twice'
                same[1].code, same[1].number, same[1].key = second, 0, same[1].key + ('twice',)
            # Stage 4c (2026-12-11): an area's own document cut from the whole it is printed in
            # (the old edukacja wczesnoszkolna's działy IX-XIII) - the reader needs the whole, as
            # it numbers działy from I. The other działy's words go to `skipped`, for the check.
            if part.get('only'):
                top = lambda c: c.removeprefix('ZR ').split('.')[0]  # noqa: E731
                out_reqs = [r for r in reqs if top(r.code) not in part['only']]
                gone = [x for x in sections[first:] if top(x['code']) not in part['only']]
                skipped = skipped + [r.body for r in out_reqs] + [r.lead for r in out_reqs if r.lead]
                skipped += [f"{x['code']} {x['title']} {x.get('lead', '')}" for x in gone]
                reqs = [r for r in reqs if top(r.code) in part['only']]
                for x in gone:
                    sections.remove(x)
            out += [(r, whole) for r in reqs]
            # Every word of the part is in the data (podstawa_cover), or one of the table's column
            # heads the reader skipped.
            heads = [f"{s['code']} {s['title']} {s.get('lead', '')}" for s in sections[first:]]
            parsed = [r.body for r in reqs] + [r.lead for r in reqs if r.lead] + heads + skipped + misprinted
            left = cover.uncovered(whole, part['starts'], part['ends'], parsed, pdf.DROPPED, layout in ('dzialy', 'de', 'ew'), keep)
            if left:
                a, b = part['pages']
                log.append(f'p{a}-{b} {sum(left.values())} words of the PDF not in the data: {dict(left.most_common(25))}')
    else:
        raise ValueError(f"unknown layout {d['layout']}")
    return out, sections, log


def heading_of(code, codes):
    """The one heading of a code - domain::plan::official::heading_of: the zakres rozszerzony's
    own działy first ("ZR I.1" under "ZR I"), a heading's unnumbered requirement under it, an item
    under its parent."""
    parent = lambda c: c.rsplit('.', 1)[0]  # noqa: E731
    if code.startswith('ZR '):
        if code in codes:
            return code
        if parent(code) in codes:
            return parent(code)
    body = code.removeprefix('ZR ')
    return body if body in codes else parent(body)


STANDALONE_X = re.compile(r'(?<=\s)X(?=\s|$)', re.M)


# Function names a stacked formula spreads over lines ("sin α" over "cos α"), and the "nad" of
# a transcribed symbol of Newton, "(n nad k)": never prose.
MATH_WORDS = {'sin', 'cos', 'tg', 'ctg', 'log', 'nad'}


def prose(text):
    """The words of a text outside its formulas: runs of three or more letters of the Polish
    alphabet (the math font's comma comes out "ǡ": "0ǡgdzie" still gives "gdzie")."""
    words = re.findall(r'[a-ząćęłńóśźż]{3,}', glyphs.fold(text).lower())
    return [w for w in words if w not in MATH_WORDS]


def formulas(d, pairs, log):
    """Matematyka (2026-12-11): a requirement with a word in the math font must have its text in
    the document's `formulas` - transcribed from the page image (fractions as a/(b + c), the
    symbol of Newton as "(n nad k)", exponents as ², ⁿ), or the parsed text approved as it is.
    The prose of a transcription must be the parsed prose word for word and stand in the crop;
    only the formula is free. Returns the codes whose text was set here."""
    table = dict(d.get('formulas', {}))
    by_code = {r.code: (r, crop) for r, crop in pairs}
    for r, _ in pairs:
        if r.math and r.code not in table:
            log.append(f'{r.code} has a formula in the math font, whose text layer is unreliable: '
                       f'transcribe it from the page in podstawa_docs (or approve the parsed text): {r.body}')
    for code, text in table.items():
        if code not in by_code:
            log.append(f'formulas: no requirement {code}')
            continue
        r, crop = by_code[code]
        # Stage 4c (2026-12-11): a transcription may name the parsed symbol it replaces, when the
        # text layer reads it as a word (chemia SP II.3: the nuclide symbol A over Z before E,
        # parsed "AZE") - (text, {'aze'}).
        text, symbols = (text, set()) if isinstance(text, str) else text
        table[code] = text
        if prose(text) != [w for w in prose(r.body) if w not in symbols]:
            log.append(f'{code}: the transcription changes the prose: {prose(text)} != {prose(r.body)}')
        elif ' '.join(prose(text)) not in ' '.join(prose(crop)):
            log.append(f'{code}: the transcription\'s prose is not in the crop')
        r.lines, r.lead = [text], ''
    strays = list(d.get('strays', []))
    for entry in list(log):
        if entry in strays:
            # A piece of a stacked formula ("1" over "n"), its requirement transcribed.
            log.remove(entry)
            strays.remove(entry)
    log.extend(f'strays: {e!r} no longer comes' for e in strays)
    return set(table)


def build(d):
    pairs, sections, log = parts_of(d)
    reqs = [r for r, _ in pairs]
    transcribed = formulas(d, pairs, log)
    parse.numbering(reqs, log)
    # Stage 4c (2026-12-11): a number the act leaves out, keeping the others' (biologia SP III.9:
    # 1)-4), 6) - ISAP's text too). The list must be 1, 2 … with that one number missing.
    for code in d.get('left_out', ()):
        prefix, n = code.rsplit('.', 1)
        group = [r for r in reqs if r.code.rsplit('.', 1)[0] == prefix and r.number]
        ns = [r.number for r in group]
        entry = f'numbering {group[0].key}: {ns}' if group else None
        if entry in log and ns == [k for k in range(1, len(ns) + 2) if k != int(n)]:
            log.remove(entry)
        else:
            log.append(f'left_out: {code} is not the one number missing')
    # Stage 4c (2026-12-11): a requirement the act prints without its closing mark, checked on the
    # page image (przyroda SP VI.3 "… wskazuje ich elementy", matematyka SP IV.13 "… ułamka)").
    for code in d.get('as_printed', ()):
        entry = next((e for e in log if e.startswith(f'{code} does not end with ')), None)
        if entry:
            log.remove(entry)
        else:
            log.append(f'as_printed: {code} ends with ; . or : now')
    keys = {}
    for r, crop in pairs:
        # A table's X marks (stage 3: EO, WF) stand inside its rows' lines in the crop.
        key = keys.setdefault(id(crop), crop_key(STANDALONE_X.sub(' ', crop) if d.get('marks_x') else crop))
        if r.notes:
            # Its footnote marks stand in the crop, set against the word before them ("zm.3))").
            refs = '|'.join(re.escape(n) for n in set(r.notes))
            key = crop_key(re.sub(rf'(?<=[^\s\d])(?:{refs})', '', STANDALONE_X.sub(' ', crop) if d.get('marks_x') else crop))
        # A requirement of two paragraphs apart (a block's 'whole', stage 3) stands in it piece
        # by piece.
        pieces = r.lines if r.key[-1] == 'whole' and len(r.lines) > 1 and r.soft else [r.body]
        if r.code not in transcribed and any(crop_key(p) not in key for p in pieces):
            log.append(f'{r.code} not found whole in its cropped extract')
    same, differ = 0, []
    if d.get('isap'):
        sec = isap_section(d['isap'])
        for r in reqs:
            if isap_norm(r.body) in sec:
                same += 1
            else:
                differ.append(r.code)
    zr = sum(1 for r in reqs if r.code.startswith('ZR '))
    print(f"{d['out']}: {len(reqs)} requirements ({len(reqs) - zr} zakres podstawowy, {zr} rozszerzony), "
          f"{len(sections)} headings")
    codes = {s['code'] for s in sections}
    for r in reqs:
        if heading_of(r.code, codes) not in codes:
            log.append(f'{r.code}: no heading {heading_of(r.code, codes)}')
    # Stage 4c (2026-12-11): and no heading without a requirement at or below it, as
    # domain::plan::official::sections_for_class and the data test have it - historia SP IV's
    # optional topics had come out as nine titles alone.
    used = [heading_of(r.code, codes) for r in reqs]
    for c in sorted(codes):
        if not any(u == c or u.startswith(f'{c}.') for u in used):
            log.append(f'heading {c} with no requirement')
    # Phase 25 B2 (2026-12-12, the user: mark them): optional requirements, with the act's own
    # word - every requirement under an optional heading of the 2025-2026 texts (`X.F`: "Wymagania
    # fakultatywne (nauczyciel realizuje przynajmniej jedno …)", "Wymagania do wyboru"), and
    # fizyka's requirements marked by a footnote "Wymaganie fakultatywne, w przypadku którego
    # decyzję o jego zrealizowaniu … podejmuje nauczyciel" (the spec names those footnotes).
    titles = {s['code']: s['title'] for s in sections}
    notes = set(d.get('optional_notes', ()))
    optional = {}
    for r in reqs:
        h = heading_of(r.code, codes)
        if h.endswith('.F'):
            title = titles.get(h, '')
            if title.startswith('Wymagania do wyboru'):
                optional[r.code] = 'do wyboru'
            elif title.startswith('Wymagania fakultatywne'):
                optional[r.code] = 'fakultatywne'
            else:
                log.append(f'{r.code}: optional heading {h} titled {title[:40]!r}')
        elif notes & set(r.notes):
            optional[r.code] = 'fakultatywne'
    seen = {n for r in reqs for n in r.notes}
    for n in sorted(notes - seen):
        log.append(f'optional footnote {n} marks no requirement')
    if optional:
        words = sorted(set(optional.values()))
        print(f'  optional: {len(optional)} ({", ".join(words)})')
    if d.get('isap'):
        print(f'  ISAP {d["isap"][0]}: {same} identical, {len(differ)} amended: {" ".join(differ)}')
    # Phase 25 B3 (2026-12-12): the reading lists, word for word (podstawa_lektury).
    tools = dict(extracts=extracts, crop_key=crop_key, page_w=PAGE_W, isap_norm=isap_norm,
                 isap=isap_section(d['isap']) if d.get('isap') else None)
    readings = lektury.build(d, podstawa_docs_lektury.READINGS.get(d['out'], {}), tools, log)
    noted = [f'{r.code} {"".join(r.notes)}' for r in reqs if r.notes]
    if noted:
        # Footnote references (fizyka: "Wymaganie fakultatywne") - not part of the text.
        print(f'  footnote references: {", ".join(noted)}')
    if log:
        print('  CHECKS FAILED:\n   ' + '\n   '.join(log))
        return False
    doc = {
        'subject': d['subject'],
        'school_type': d['school_type'],
        'also_school_types': d.get('also_school_types', []),
        'version': d['version'],
        'title': d['title'],
        'source_url': d['source_url'],
        'published': d['published'],
        # Official headings (2026-12-11): a long list is narrowed in local-model prompts.
        'sections': [{'code': s['code'], 'title': s['title']} for s in sections],
        **({'extended_standalone': True} if d.get('extended_standalone') else {}),
        # Stage 4c (2026-12-11): codes whose reading of an already loaded version was corrected
        # in words (domain::plan::curriculum::CurriculumFile::corrected).
        **({'corrected': d['corrected']} if d.get('corrected') else {}),
        # Phase 25 B2: the act's word for an optional requirement ("fakultatywne", "do wyboru").
        'requirements': [
            {'code': r.code, 'text': r.text, **({'optional': optional[r.code]} if r.code in optional else {})}
            for r in reqs
        ],
        **({'readings': readings} if readings else {}),
    }
    with open(os.path.join(OUT, d['out']), 'w', encoding='utf-8') as f:
        f.write(json.dumps(doc, ensure_ascii=False, indent=1) + '\n')
    print('  checks passed; written')
    return True


def main(names):
    docs = [d for d in ALL_DOCS if not names or d['out'] in names]
    if names and len(docs) != len(names):
        sys.exit(f'unknown document in {names}')
    ok = all([build(d) for d in docs])
    sys.exit(0 if ok else 1)


if __name__ == '__main__':
    main(sys.argv[1:])
