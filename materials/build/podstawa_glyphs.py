"""Phase 25 (2026-12-11): characters of the official PDFs that their text layer gets wrong or loses.

- **Doubled math letters.** Matematyka's formulas are set in a math-italic font whose character
  map gives every glyph twice: "n" comes out "𝑛𝑛", "ax + by" as "𝑎𝑎𝑥𝑥 + 𝑏𝑏𝑦𝑦". A run of math
  letters that doubles exactly is taken once, and written as the plain letter (NFKC: 𝑥 -> x,
  𝛼 -> α) - the reader and the local models both handle "x" better than U+1D465.
- **Raised and lowered text.** An exponent or an index is its own smaller word touching the one
  it belongs to ("CaCO" + "3", "NAD" + "+", "a" + "3"). Joined plainly, "a3 + b3" would not say
  a³ + b³, so it is written with the Unicode superscript or subscript characters where every
  character has one, and as ^(…) / _(…) where not.
- **Comparison.** `fold` undoes both (NFKC maps ³ back to 3), for the checks against pdftotext's
  own crop and against ISAP's HTML, which write the same text plainly.
"""
import re
import unicodedata

# The Mathematical Alphanumeric Symbols block.
MATH = re.compile(r'[\U0001D400-\U0001D7FF]+')

SUP = dict(zip(
    '0123456789+-−=()abcdefghijklmnoprstuvwxyzα',
    '⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁻⁼⁽⁾ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻᵅ',
))
# Subscripts: digits and signs only. Unicode has a subscript a but none for b or w, so chemia's
# "Ka, Kb, Ks, pKw" would come out half one way and half the other; letters take _a, _b, _w.
SUB = dict(zip('0123456789+-−=()', '₀₁₂₃₄₅₆₇₈₉₊₋₋₌₍₎'))

# What can be raised or lowered: letters, digits and signs - never punctuation. In matematyka's
# formula lines a normal-size comma after a tall math word would otherwise pass for an exponent.
SCRIPT = re.compile(r'^[0-9A-Za-zα-ω+\-−=()]+$')


def undouble(text):
    """Every run of math letters that doubles exactly, taken once and as plain letters."""
    def one(m):
        run = m.group(0)
        if len(run) % 2 == 0 and run[0::2] == run[1::2]:
            run = run[0::2]
        return unicodedata.normalize('NFKC', run)
    return MATH.sub(one, text)


def scripted(text, raised):
    """`text` as a superscript (`raised`) or a subscript."""
    table = SUP if raised else SUB
    if all(c in table for c in text):
        return ''.join(table[c] for c in text)
    mark = '^' if raised else '_'
    return f'{mark}{text}' if len(text) == 1 else f'{mark}({text})'


def fold(text):
    """For comparisons only: superscripts and subscripts as plain characters, math letters once."""
    text = undouble(text)
    text = re.sub(r'[\^_]\(([^)]*)\)|[\^_](\S)', lambda m: m.group(1) or m.group(2), text)
    return unicodedata.normalize('NFKC', text)
