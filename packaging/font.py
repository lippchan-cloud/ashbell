"""Build the subset of Noto Serif SC used by Ashbell. Run at the project root."""
import sys
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset

chars = set(''.join(p.read_text() for p in list(Path('src').glob('*.rs'))+[Path('assets/chronicle.txt')]))
chars.update(map(chr,range(32,127)))
font=TTFont(sys.argv[1])
miss={c for c in chars if c.isprintable() and ord(c) not in font.getBestCmap()}
assert not miss, miss
sub=subset.Subsetter()
sub.populate(text=''.join(sorted(chars)))
sub.subset(font)
instantiateVariableFont(font,{'wght':620},inplace=True)
font.save('assets/ash.ttf')
print(len(chars),'glyphs')
Path('assets/glyphs.txt').write_text(''.join(c for c in sorted(chars) if c.isprintable()))
