#!/usr/bin/env python3
"""Build the book: check Rust examples, then write book.md and book.html.

Run from anywhere:  python3 book/build_book.py        (English)
                    python3 book/build_book.py ar     (Arabic, right to left)
Outputs (in book/): book.md / book.html  (English)
                    book-ar.md / book-ar.html  (Arabic)
The Rust example checker runs for English only: the Arabic chapters contain the same code.
"""
import html
import pathlib
import re
import subprocess
import sys

BOOK = pathlib.Path(__file__).resolve().parent

CHAPTERS = [
    ("Introduction", "00-introduction.md"),
    ("Part I: Rust", "rust/01-setup-and-hello.md"),
    ("Part I: Rust", "rust/02-variables-types-control.md"),
    ("Part I: Rust", "rust/03-ownership-and-borrowing.md"),
    ("Part I: Rust", "rust/04-structs-enums-match.md"),
    ("Part I: Rust", "rust/05-option-result-errors.md"),
    ("Part I: Rust", "rust/06-collections-and-strings.md"),
    ("Part I: Rust", "rust/07-traits-and-generics.md"),
    ("Part I: Rust", "rust/08-closures-and-iterators.md"),
    ("Part I: Rust", "rust/09-lifetimes-modules-tests.md"),
    ("Part I: Rust", "rust/10-concurrency-and-async.md"),
    ("Part II: Laravel for Rust", "laravel/11-framework-tour.md"),
    ("Part II: Laravel for Rust", "laravel/12-routing-and-handlers.md"),
    ("Part II: Laravel for Rust", "laravel/13-validation-and-requests.md"),
    ("Part II: Laravel for Rust", "laravel/14-models-migrations-queries.md"),
    ("Part II: Laravel for Rust", "laravel/15-responses-auth-permissions.md"),
    ("Part II: Laravel for Rust", "laravel/16-queues-and-events.md"),
    ("Part II: Laravel for Rust", "laravel/17-testing.md"),
    ("Part II: Laravel for Rust", "laravel/18-build-a-resource.md"),
    ("Part II: Laravel for Rust", "laravel/19-production.md"),
    ("Appendix", "appendix-a-cheatsheet-and-answers.md"),
    ("Appendix", "appendix-b-project-workflow.md"),
]

STRINGS = {
    "en": {
        "html": "en", "dir": "ltr", "manifest": "book-en.webmanifest", "theme": "#2f6f8f",
        "title": "From Zero to Hero: Rust and Laravel for Rust",
        "title_short": "From Zero to Hero",
        "subtitle": "Rust and Laravel for Rust",
        "find": "Find a chapter",
        "finished": "I finished this chapter",
        "parts": {},
    },
    "ar": {
        "html": "ar", "dir": "rtl", "manifest": "book-ar.webmanifest", "theme": "#1f8a5b",
        "title": "من الصفر إلى الاحتراف: Rust و Laravel for Rust",
        "title_short": "من الصفر إلى الاحتراف",
        "subtitle": "Rust و Laravel for Rust",
        "find": "ابحث عن فصل",
        "finished": "أنهيت هذا الفصل",
        "parts": {
            "Introduction": "المقدمة",
            "Part I: Rust": "الجزء الأول: Rust",
            "Part II: Laravel for Rust": "الجزء الثاني: Laravel for Rust",
            "Appendix": "الملاحق",
        },
    },
}


def chapter_list(lang="en"):
    if lang == "en":
        return CHAPTERS
    labels = STRINGS[lang]["parts"]
    return [(labels[part], "ar/" + rel) for part, rel in CHAPTERS]


FENCE = re.compile(r"^```(\S*)\s*$")
BADGE = {
    "rust": ("compiled", "ok"),
    "rust,fails": ("fails on purpose", "warn"),
    "rust,snippet": ("fragment", "muted"),
    "rust,laravel": ("Laravel reference", "laravel"),
}


def slug(text):
    text = re.sub(r"[`*_]", "", text).strip().lower()
    text = re.sub(r"[^\w\s-]", "", text, flags=re.UNICODE)
    return re.sub(r"\s+", "-", text).strip("-")


CMD_NAMES = {"cargo", "rustc", "rustup", "laravel"}
VERB_CLASS = {
    "new": "c-new", "init": "c-new", "add": "c-new", "create": "c-new",
    "install": "c-new", "make:migration": "c-new",
    "delete": "c-del", "remove": "c-del", "rm": "c-del", "drop": "c-del",
    "clean": "c-del", "destroy": "c-del", "uninstall": "c-del",
    "run": "c-run", "dev": "c-run", "serve": "c-run", "start": "c-run",
    "queue:work": "c-run", "watch": "c-run",
    "test": "c-test", "check": "c-test", "clippy": "c-test", "fmt": "c-test",
    "audit": "c-test", "list": "c-test", "route:list": "c-test",
    "build": "c-build", "release": "c-build", "generate": "c-build",
    "openapi:generate": "c-build", "migrate": "c-build", "update": "c-build",
    "publish": "c-build",
}
SHELL_LANGS = {"bash", "shell", "sh"}


def token_class(token, first):
    if first and token in CMD_NAMES:
        return "c-cmd"
    if token in VERB_CLASS:
        return VERB_CLASS[token]
    if token.startswith("-"):
        return "c-flag"
    return "c-arg"


def shell_html(line):
    if not line.strip():
        return ""
    if line.lstrip().startswith("#"):
        return f'<span class="c-comment">{html.escape(line, quote=False)}</span>'
    out, first = [], True
    for token in re.findall(r"\s+|\S+", line):
        if token.isspace():
            out.append(token)
            continue
        cls = token_class(token, first)
        if first and token not in CMD_NAMES:
            cls = "c-plain"
        first = False
        out.append(f'<span class="{cls}">{html.escape(token, quote=False)}</span>')
    return "".join(out)


def code_html(text):
    words = text.split()
    if words and words[0] in CMD_NAMES:
        return f'<code class="cmdline">{shell_html(text)}</code>'
    return f"<code>{html.escape(text, quote=False)}</code>"


LEGEND_HTML = (
    '<div class="legend"><div class="legend-row">'
    '<span class="c-cmd">cargo</span> <span class="c-new">new</span> <span class="c-arg">hello</span>'
    '<span class="lg">creates</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-run">run</span>'
    '<span class="lg">runs a program or server</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-test">test</span>'
    '<span class="lg">checks and tests</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-build">build</span>'
    '<span class="lg">builds and generates</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-del">delete</span>'
    '<span class="lg">removes something</span></div>'
    '<div class="legend-row"><span class="c-arg">orange</span> = names you choose, '
    '<span class="c-flag">gray</span> = flags, <span class="c-comment">italic gray</span> = comments</div>'
    "</div>"
)

LEGEND_AR_HTML = (
    '<div class="legend"><div class="legend-row">'
    '<span class="c-cmd">cargo</span> <span class="c-new">new</span> <span class="c-arg">hello</span>'
    '<span class="lg">ينشئ</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-run">run</span>'
    '<span class="lg">يشغّل برنامجاً أو خادماً</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-test">test</span>'
    '<span class="lg">يفحص ويختبر</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-build">build</span>'
    '<span class="lg">يبني ويولّد</span></div>'
    '<div class="legend-row"><span class="c-cmd">cargo</span> <span class="c-del">delete</span>'
    '<span class="lg">يحذف شيئاً</span></div>'
    '<div class="legend-row"><span class="c-arg">برتقالي</span> = أسماء تختارها، '
    '<span class="c-flag">رمادي</span> = خيارات، <span class="c-comment">رمادي مائل</span> = تعليقات</div>'
    "</div>"
)


def inline(text):
    parts = text.split("`")
    out = []
    for index, part in enumerate(parts):
        if index % 2:
            out.append(code_html(part))
            continue
        piece = html.escape(part, quote=False)
        piece = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", piece)
        piece = re.sub(r"(?<![\w*])\*([^*\s][^*]*)\*(?![\w*])", r"<em>\1</em>", piece)
        piece = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", r'<a href="\2">\1</a>', piece)
        out.append(piece)
    return "".join(out)


def convert(markdown, chapter_id, lang="en"):
    out, lines, i = [], markdown.split("\n"), 0
    while i < len(lines):
        line = lines[i]
        fence = FENCE.match(line)
        if fence:
            info = fence.group(1) or "text"
            body = []
            i += 1
            while i < len(lines) and lines[i].strip() != "```":
                body.append(lines[i])
                i += 1
            i += 1
            label = BADGE.get(info)
            badge = ""
            if label:
                badge = f'<span class="badge {label[1]}">{label[0]}</span>'
            lang_tag = "rust" if info.startswith("rust") else info
            if info in SHELL_LANGS:
                inner = "\n".join(shell_html(x) for x in body)
            else:
                inner = html.escape(chr(10).join(body))
            out.append(
                f'<div class="codeblock"><div class="codebar">{badge}'
                f'<span class="lang">{html.escape(info)}</span>'
                f'<button class="copy" type="button">Copy</button></div>'
                f'<pre><code class="language-{lang_tag}">{inner}</code></pre></div>'
            )
            continue
        if line.strip() == "{{legend}}":
            out.append(LEGEND_AR_HTML if lang == "ar" else LEGEND_HTML)
            i += 1
            continue
        heading = re.match(r"^(#{1,4})\s+(.*)$", line)
        if heading:
            level = len(heading.group(1))
            text = heading.group(2)
            hid = f"{chapter_id}-{slug(text)}"
            out.append(f'<h{level} id="{hid}">{inline(text)}</h{level}>')
            i += 1
            continue
        if line.startswith("|") and i + 1 < len(lines) and re.match(r"^\|[\s:|-]+\|$", lines[i + 1].strip()):
            head = [c.strip() for c in line.strip().strip("|").split("|")]
            rows = []
            i += 2
            while i < len(lines) and lines[i].startswith("|"):
                rows.append([c.strip() for c in lines[i].strip().strip("|").split("|")])
                i += 1
            t = ["<div class='tablewrap'><table><thead><tr>"]
            t += [f"<th>{inline(c)}</th>" for c in head]
            t.append("</tr></thead><tbody>")
            for row in rows:
                t.append("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in row) + "</tr>")
            t.append("</tbody></table></div>")
            out.append("".join(t))
            continue
        if re.match(r"^\s*-\s+", line):
            items = []
            while i < len(lines) and re.match(r"^\s*-\s+", lines[i]):
                items.append(re.sub(r"^\s*-\s+", "", lines[i]))
                i += 1
            out.append("<ul>" + "".join(f"<li>{inline(x)}</li>" for x in items) + "</ul>")
            continue
        if re.match(r"^\d+\.\s+", line):
            items = []
            while i < len(lines) and re.match(r"^\d+\.\s+", lines[i]):
                items.append(re.sub(r"^\d+\.\s+", "", lines[i]))
                i += 1
            out.append("<ol>" + "".join(f"<li>{inline(x)}</li>" for x in items) + "</ol>")
            continue
        if line.strip() == "---":
            out.append("<hr>")
            i += 1
            continue
        if not line.strip():
            i += 1
            continue
        para = [line]
        i += 1
        while i < len(lines) and lines[i].strip() and not re.match(r"^(#|```|\||\s*-\s|\d+\.\s|---)", lines[i]):
            para.append(lines[i])
            i += 1
        out.append(f"<p>{inline(' '.join(p.strip() for p in para))}</p>")
    return "\n".join(out)


def read_chapters(lang="en"):
    return [(part, rel, (BOOK / rel).read_text(encoding="utf-8")) for part, rel in chapter_list(lang)]


def write_markdown(chapters, lang="en"):
    parts = [f"<!-- Built from {len(chapters)} chapter files. Edit the sources, then rebuild. -->\n"]
    for _, _, text in chapters:
        parts.append(text.rstrip() + "\n\n---\n")
    name = "book-ar.md" if lang == "ar" else "book.md"
    (BOOK / name).write_text("\n".join(parts), encoding="utf-8")


CSS = """
:root{--ink:#17191e;--paper:#faf8f3;--card:#fff;--line:#e6e1d6;--accent:#c8552a;--ok:#2d7a4f;--warn:#9a6a00;--mute:#6b6f78;--code:#1d2027;--code-ink:#e7e4dc;--lang:#2f6f8f}
html{scrollbar-width:thin;scrollbar-color:var(--line) var(--paper)}
::-webkit-scrollbar{width:12px;height:12px}
::-webkit-scrollbar-track{background:var(--paper)}
::-webkit-scrollbar-thumb{background:var(--line);border-radius:99px;border:3px solid var(--paper)}
::-webkit-scrollbar-thumb:hover{background:var(--mute)}
.unwind{position:fixed;bottom:22px;inset-inline-end:22px;z-index:50;width:60px;height:60px;border-radius:50%;background:#f39c2e;display:grid;place-items:center;box-shadow:0 10px 24px -8px rgba(243,156,46,.7);transition:transform .2s ease}
.unwind:hover,.unwind:focus-visible{transform:translateY(-3px) scale(1.05)}
.unwind svg{width:30px;height:30px;stroke:#1d1d1d;fill:none;stroke-width:2;stroke-linecap:round;stroke-linejoin:round}
.unwind span{position:absolute;inset-inline-end:72px;top:50%;white-space:nowrap;background:#fff;color:#1d1d1d;font-size:14px;font-weight:700;padding:8px 14px;border-radius:99px;box-shadow:0 8px 20px -10px rgba(0,0,0,.35);opacity:0;transform:translate(8px,-50%);pointer-events:none;transition:opacity .2s ease,transform .2s ease}
.unwind:hover span,.unwind:focus-visible span{opacity:1;transform:translate(0,-50%)}
@media (prefers-reduced-motion:reduce){.unwind{transition:none}}
*{box-sizing:border-box}html{scroll-behavior:smooth}
body{margin:0;background:var(--paper);color:var(--ink);font:17px/1.8 "Tajawal","Segoe UI",system-ui,sans-serif}
.layout{display:grid;grid-template-columns:300px 1fr;min-height:100vh}
nav{position:sticky;top:0;height:100vh;overflow:auto;background:#fff;border-inline-end:1px solid var(--line);padding:20px 16px}
nav h1{font-size:19px;margin:0 0 4px}nav .sub{color:var(--mute);font-size:13px;margin-bottom:12px}
nav input{width:100%;padding:7px 10px;border:1px solid var(--line);border-radius:8px;font:inherit;margin-bottom:10px}
nav .part{font-size:12px;text-transform:uppercase;letter-spacing:.08em;color:var(--accent);margin:14px 0 4px;font-weight:700}
nav a{display:flex;gap:8px;align-items:center;color:var(--ink);text-decoration:none;padding:5px 8px;border-radius:7px;font-size:15px}
nav a:hover,nav a.on{background:#f4efe6}
nav a .tick{width:16px;height:16px;border:1.5px solid #c9c2b3;border-radius:4px;flex:none}
nav a.done .tick{background:var(--ok);border-color:var(--ok)}
.progress{height:6px;background:var(--line);border-radius:9px;margin:8px 0 2px;overflow:hidden}.progress i{display:block;height:100%;width:0;background:var(--accent)}
main{max-width:860px;padding:34px 28px 80px}
section.chapter{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:30px 34px;margin-bottom:26px}
h1,h2,h3,h4{line-height:1.3;text-wrap:balance}
h1{font-size:34px;margin:0 0 10px}h2{font-size:27px;margin:0 0 12px}h3{font-size:21px;margin:26px 0 8px}h4{font-size:18px}
p{margin:10px 0}code{font-family:"JetBrains Mono",ui-monospace,Menlo,monospace;font-size:.88em;background:#f3eee4;padding:1px 5px;border-radius:5px}
pre{background:var(--code);color:var(--code-ink);padding:14px 16px;border-radius:0 0 12px 12px;overflow:auto;direction:ltr;text-align:left;margin:0}
pre code{background:none;padding:0;color:inherit;font-size:14.5px;line-height:1.6}
.codeblock{border-radius:12px;overflow:hidden;margin:14px 0;border:1px solid #2a2e37}
.codebar{display:flex;gap:8px;align-items:center;background:#15181e;color:#aab;padding:6px 10px;font:13px ui-monospace,Menlo,monospace;direction:ltr}
.codebar .lang{color:#8fb9d6}.codebar .copy{margin-inline-start:auto;background:#2b303b;color:#dfe;border:0;border-radius:6px;padding:3px 10px;cursor:pointer;font:inherit}
.badge{font:700 12px system-ui;padding:2px 8px;border-radius:99px;background:#2b303b;color:#fff}
.badge.ok{background:#2d7a4f}.badge.warn{background:#9a6a00}.badge.laravel{background:#2f6f8f}.badge.muted{background:#55596a}
.tablewrap{overflow-x:auto;margin:12px 0}table{border-collapse:collapse;width:100%;font-size:15.5px}
th,td{border-bottom:1px solid var(--line);padding:8px 8px;text-align:start;vertical-align:top}th{color:var(--mute)}
blockquote{border-inline-start:4px solid var(--accent);margin:12px 0;padding:6px 14px;background:#fdf5f0}
hr{border:0;border-top:1px solid var(--line);margin:30px 0}
.done-row{display:flex;align-items:center;gap:8px;margin-top:24px;padding-top:14px;border-top:1px solid var(--line);font-weight:700;color:var(--ok)}
input[type=checkbox]{appearance:none;-webkit-appearance:none;width:20px;height:20px;flex:none;margin:0;border:2px solid var(--ok);border-radius:6px;background:#fff;cursor:pointer;display:inline-grid;place-content:center;transition:background .15s}
input[type=checkbox]::before{content:"";width:10px;height:10px;transform:scale(0);transition:transform .15s;clip-path:polygon(14% 44%,0 65%,50% 100%,100% 16%,80% 0%,43% 62%);background:#fff}
input[type=checkbox]:checked{background:var(--ok)}
input[type=checkbox]:checked::before{transform:scale(1)}
input[type=checkbox]:focus-visible{outline:3px solid #cfe9dc;outline-offset:2px}
a{color:var(--accent-2,#2f6f8f)}
/* command colours: one colour per kind of action, used everywhere a command appears */
.c-cmd{color:#2dd4bf;font-weight:700}.c-new{color:#4ade80}.c-del{color:#f87171}
.c-run{color:#60a5fa}.c-test{color:#c084fc}.c-build{color:#fbbf24}
.c-arg{color:#fb923c}.c-flag{color:#94a3b8}.c-comment{color:#64748b;font-style:italic}.c-plain{color:inherit}
code.cmdline{background:#1d2027;color:#e7e4dc;padding:2px 7px;border-radius:6px;font-size:.92em;white-space:nowrap}
.legend{background:#15181e;border-radius:12px;padding:14px 16px;margin:14px 0;font:15px/2 ui-monospace,Menlo,monospace;color:#e7e4dc;direction:ltr}
.legend-row{display:flex;flex-wrap:wrap;gap:6px;align-items:baseline}.legend .lg{color:#9aa3b2;font-family:system-ui;margin-inline-start:6px}
:focus-visible{outline:3px solid var(--lang);outline-offset:2px}
@media (max-width:900px){.layout{grid-template-columns:1fr}nav{position:static;height:auto}main{padding:18px 14px}section.chapter{padding:20px}}
@media (prefers-reduced-motion:reduce){*{scroll-behavior:auto!important;transition:none!important}}
html[data-theme=dark]{--ink:#e9e6df;--paper:#121419;--card:#1a1d24;--line:#2c313c;--mute:#9aa0ab;--accent-2:#6fb3d6}
html[data-theme=dark] code{background:#262b35}
html[data-theme=dark] blockquote{background:#22181a}
html[data-theme=dark] nav{background:#161922}
html[data-theme=dark] nav a:hover,html[data-theme=dark] nav a.on{background:#22262f}
html[data-theme=dark] .done-row{color:#6fd39c}
.themebtn{margin-top:10px;font:inherit;font-size:14px;padding:6px 12px;border-radius:10px;border:1px solid var(--line);background:var(--card);color:var(--ink);cursor:pointer;width:100%}
.readbar{position:fixed;top:0;left:0;height:4px;width:0;background:linear-gradient(90deg,var(--accent),var(--lang));z-index:50;transition:width .15s}
section.chapter{animation:rise .6s ease both}
@keyframes rise{from{opacity:0;transform:translateY(12px)}to{opacity:1;transform:none}}
.codebar .copy{transition:transform .15s}.codebar .copy:hover{transform:scale(1.06)}
.codebar .copy:active{transform:scale(.95)}
@media (prefers-reduced-motion:reduce){section.chapter{animation:none}}
"""

JS = """
const KEY='zero-to-hero-book-done';
const AR=document.documentElement.lang==='ar';
let done=new Set();try{done=new Set(JSON.parse(localStorage.getItem(KEY)||'[]'))}catch(e){}
function save(){try{localStorage.setItem(KEY,JSON.stringify([...done]))}catch(e){}refresh()}
function refresh(){
  const ids=[...document.querySelectorAll('section.chapter')].map(s=>s.id);
  document.querySelectorAll('nav a[data-id]').forEach(a=>a.classList.toggle('done',done.has(a.dataset.id)));
  document.querySelectorAll('section.chapter input[type=checkbox]').forEach(c=>c.checked=done.has(c.closest('section').id));
  document.querySelector('.progress i').style.width=(done.size/ids.length*100)+'%';
  document.getElementById('progtxt').textContent=done.size+' / '+ids.length+(AR?' فصول منتهية':' chapters done');
}
document.querySelectorAll('section.chapter input[type=checkbox]').forEach(c=>c.addEventListener('change',()=>{
  const id=c.closest('section').id;c.checked?done.add(id):done.delete(id);save();
}));
document.querySelectorAll('.copy').forEach(b=>b.addEventListener('click',async()=>{
  const code=b.closest('.codeblock').querySelector('code').textContent;
  try{await navigator.clipboard.writeText(code);b.textContent=AR?'نُسخ':'Copied';}catch(e){b.textContent=AR?'حدّد وانسخ':'Select & copy';}
  setTimeout(()=>b.textContent=AR?'نسخ':'Copy',1500);
}));
document.getElementById('find').addEventListener('input',e=>{
  const q=e.target.value.trim().toLowerCase();
  document.querySelectorAll('nav a[data-id]').forEach(a=>{a.style.display=(!q||a.textContent.toLowerCase().includes(q))?'':'none'});
});
const links=[...document.querySelectorAll('nav a[data-id]')];
const io=new IntersectionObserver(es=>es.forEach(en=>{if(en.isIntersecting){links.forEach(a=>a.classList.toggle('on',a.dataset.id===en.target.id))}}),{rootMargin:'-30% 0px -60% 0px'});
document.querySelectorAll('section.chapter').forEach(s=>io.observe(s));
const readbar=document.createElement('div');readbar.className='readbar';document.body.prepend(readbar);
window.addEventListener('scroll',()=>{const h=document.documentElement;readbar.style.width=(h.scrollTop/Math.max(1,h.scrollHeight-h.clientHeight)*100)+'%'},{passive:true});
const themeBtn=document.getElementById('theme');
function applyTheme(t){document.documentElement.dataset.theme=t;try{localStorage.setItem('book-theme',t)}catch(e){}themeBtn.textContent=t==='dark'?(AR?'☀︎ وضع فاتح':'☀︎ Light mode'):(AR?'☾ وضع داكن':'☾ Dark mode')}
themeBtn.addEventListener('click',()=>applyTheme(document.documentElement.dataset.theme==='dark'?'light':'dark'));
applyTheme(localStorage.getItem('book-theme')||(matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light'));
refresh();
"""


def build_html(chapters, lang="en"):
    T = STRINGS[lang]
    nav, body = [], []
    last_part = None
    for part, rel, text in chapters:
        chapter_id = "ch-" + pathlib.Path(rel).stem.split("-")[0]
        if part != last_part:
            nav.append(f'<div class="part">{html.escape(part)}</div>')
            last_part = part
        title_match = re.search(r"^#\s+(.*)$", text, flags=re.M)
        title = title_match.group(1) if title_match else rel
        nav.append(f'<a href="#{chapter_id}" data-id="{chapter_id}"><span class="tick"></span>{inline(title)}</a>')
        content = convert(text, chapter_id, lang)
        body.append(
            f'<section class="chapter" id="{chapter_id}">{content}'
            f'<label class="done-row"><input type="checkbox"> {T["finished"]}</label></section>'
        )
    return f"""<!DOCTYPE html>
<html lang="{T['html']}" dir="{T['dir']}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{T['title']}</title>
<meta property="og:type" content="book">
<meta property="og:title" content="{T['title']}">
<meta property="og:image" content="https://cupcoding.com/icons/og-image.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" type="image/svg+xml" href="icons/book.svg">
<link rel="apple-touch-icon" href="icons/book-192.png">
<link rel="manifest" href="{T['manifest']}">
<meta name="theme-color" content="{T['theme']}">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Tajawal:wght@400;700;900&family=JetBrains+Mono:wght@400;600&display=swap" rel="stylesheet">
<style>{CSS}</style>
</head>
<body>
<div class="layout">
<nav>
  <h1>{T['title_short']}</h1>
  <div class="sub">{T['subtitle']}</div>
  <div class="progress"><i></i></div>
  <button class="themebtn" id="theme" type="button"></button>
  <div class="sub" id="progtxt"></div>
  <input id="find" type="search" placeholder="{T['find']}" aria-label="{T['find']}">
  {''.join(nav)}
</nav>
<main>
{''.join(body)}
<footer style="text-align:center;margin-top:48px;color:#6b6f78;font-size:15px">
<div>Code: <a href="https://github.com/obadatarazi/laravel-rust-base" target="_blank" rel="noopener">github.com/obadatarazi/laravel-rust-base</a></div>
<div style="margin-top:6px">Powered by <a href="https://cupcoding.com/" target="_blank" rel="noopener" aria-label="CupCoding"><img src="icons/cupcoding-logo.png" alt="CupCoding" style="height:24px;width:auto;vertical-align:middle;border:0"></a></div>
</footer>
</main>
</div>
<a class="unwind" href="https://cupcoding.com/unwind" target="_blank" rel="noopener" aria-label="Stressed or bored? Take a break" title="Stressed or bored? Take a break"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 8h12v6a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z"/><path d="M16 10h1.5a2.5 2.5 0 0 1 0 5H16"/><path d="M8 3c0 1 1 1 1 2M12 3c0 1 1 1 1 2"/></svg><span>Need a break?</span></a>
<script>{JS}</script>
</body>
</html>
"""


def run_checks():
    result = subprocess.run(
        [sys.executable, str(BOOK / "checks" / "check_rust.py")],
        capture_output=True, text=True,
    )
    print(result.stdout.strip().splitlines()[-1])
    return result.returncode == 0


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    lang = "ar" if "ar" in argv else "en"
    suffix = "-ar" if lang == "ar" else ""
    chapters = read_chapters(lang)
    write_markdown(chapters, lang)
    (BOOK / f"book{suffix}.html").write_text(build_html(chapters, lang), encoding="utf-8")
    print(f"wrote {BOOK / ('book' + suffix + '.md')} and {BOOK / ('book' + suffix + '.html')}")
    if lang == "en" and not run_checks():
        print("Rust example check FAILED")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
