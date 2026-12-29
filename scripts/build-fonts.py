"""Cut the site's fonts: python scripts/build-fonts.py <PretendardVariable.ttf> <rubik-latin-700-normal.woff2>  (needs fonttools, brotli)
The first file holds every character the site uses now; the second holds the rest of KS X 1001 and is only fetched when a new word needs it."""
import glob, subprocess, sys
text = ''.join(open(name, encoding='utf8').read() for name in ['app.js', 'engine.js', 'draft.js', 'index.html', 'docs/readme/results.json', *glob.glob('ui/*.js'), *glob.glob('pages/*.html'), 'scripts/pages.mjs'])
common = {bytes([a, b]).decode('euc-kr') for a in range(0xB0, 0xC9) for b in range(0xA1, 0xFF)}
latin = {chr(i) for i in range(32, 127)} | set('·×–—…‘’“”→←↑↓✓%±•')
used = ({c for c in text if '가' <= c <= '힣'} & common) | latin
def cut(source, target, chars, *extra):
    subprocess.run([sys.executable, '-m', 'fontTools.subset', source, '--unicodes=' + ','.join('%X' % ord(c) for c in sorted(chars)), '--flavor=woff2', '--layout-features=kern,tnum,calt,ccmp', '--output-file=' + target, *extra], check=True)
def ranges(chars):
    out = []
    for n in sorted(map(ord, chars)):
        if out and out[-1][1] == n - 1: out[-1][1] = n
        else: out.append([n, n])
    return ','.join('U+%X' % a if a == b else 'U+%X-%X' % (a, b) for a, b in out)
cut(sys.argv[1], 'fonts/pretendard.woff2', used)
cut(sys.argv[1], 'fonts/pretendard-rest.woff2', common - used)
cut(sys.argv[2], 'fonts/rubik-digits.woff2', set('0123456789'))
face = "@font-face{font-family:%s;src:url(./%s) format('woff2');font-weight:%s;font-display:swap;unicode-range:%s}\n"
open('fonts/fonts.css', 'w').write('/* Made by scripts/build-fonts.py */\n'
    + face % ('Pretendard', 'pretendard.woff2', '45 920', ranges(used)) + face % ('Pretendard', 'pretendard-rest.woff2', '45 920', ranges(common - used))
    + face % ('Rubik', 'rubik-digits.woff2', '700', 'U+30-39'))
