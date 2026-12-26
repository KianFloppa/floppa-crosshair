#!/usr/bin/env python3
"""Builds the Floppa Crosshair website (https://floppacrosshair.pages.dev) into updates/.

Version: 1.0.0 (2026-12-13)

Same design system as floppaboost.pages.dev and floppastreamchat.pages.dev (fonts, header, footer, security headers,
sitemap rules), with a green accent. Facts on the site come from the project itself:
  - version, date, SHA-256 and size from updates/version.json and updates/FloppaCrosshair.exe
  - the patch notes from updates/changelog.json (written by release.sh)
It also writes sitemap.xml (lastmod = the day a page really changed, kept in tools/site_lastmod.json), robots.txt,
llms.txt, security.txt, 404.html, the icons and the share picture assets/og.png. No scripts: every page is plain HTML.

Never moves /FloppaCrosshair.exe or /version.json (links and a later updater rely on them).
Usage: python3 tools/build_site.py   (release.sh runs it)
"""
import datetime
import hashlib
import html
import io
import json
import pathlib
import zoneinfo

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "updates"
SRC = ROOT / "tools" / "site"
HOST = "https://floppacrosshair.pages.dev"
PATREON = "https://www.patreon.com/c/kianfloppa"
IMPRINT = "https://mein.online-impressum.de/kianfloppa/"
CONTACT = "https://floppaland.com/contact/"
DISCORD = "https://discord.gg/eMkAEEGpPB"
GITHUB = "https://github.com/KianFloppa/floppa-crosshair"
BING = "9A0A752A0233CA00ADC194C65C154B3F"  # same Bing Webmaster code on every KianFloppa site
INDEXNOW_KEY = "2eec03b28cc51d2fb12f4be04ae509b4"
GOOGLE_FILE = "googlee3e2342532254b80.html"  # same Google Search Console verification file as the other KianFloppa sites
EXE = "FloppaCrosshair.exe"
TODAY = datetime.datetime.now(zoneinfo.ZoneInfo("Europe/Berlin")).date()
MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]

e = html.escape


# Platform icons in the download buttons (2026-12-22, Kian's pick): Windows (Devicon, MIT), Tux (Simple Icons, CC0). Styled by svg.osi in site.css.
WIN_SVG = '<svg class="osi" viewBox="0 0 128 128" aria-hidden="true"><path d="M67.328 67.331h60.669V128H67.328zm-67.325 0h60.669V128H.003zM67.328 0h60.669v60.669H67.328zM.003 0h60.669v60.669H.003z"/></svg>'
TUX_SVG = '<svg class="osi" viewBox="0 0 24 24" aria-hidden="true"><path d="M12.504 0c-.155 0-.315.008-.48.021-4.226.333-3.105 4.807-3.17 6.298-.076 1.092-.3 1.953-1.05 3.02-.885 1.051-2.127 2.75-2.716 4.521-.278.832-.41 1.684-.287 2.489a.424.424 0 00-.11.135c-.26.268-.45.6-.663.839-.199.199-.485.267-.797.4-.313.136-.658.269-.864.68-.09.189-.136.394-.132.602 0 .199.027.4.055.536.058.399.116.728.04.97-.249.68-.28 1.145-.106 1.484.174.334.535.47.94.601.81.2 1.91.135 2.774.6.926.466 1.866.67 2.616.47.526-.116.97-.464 1.208-.946.587-.003 1.23-.269 2.26-.334.699-.058 1.574.267 2.577.2.025.134.063.198.114.333l.003.003c.391.778 1.113 1.132 1.884 1.071.771-.06 1.592-.536 2.257-1.306.631-.765 1.683-1.084 2.378-1.503.348-.199.629-.469.649-.853.023-.4-.2-.811-.714-1.376v-.097l-.003-.003c-.17-.2-.25-.535-.338-.926-.085-.401-.182-.786-.492-1.046h-.003c-.059-.054-.123-.067-.188-.135a.357.357 0 00-.19-.064c.431-1.278.264-2.55-.173-3.694-.533-1.41-1.465-2.638-2.175-3.483-.796-1.005-1.576-1.957-1.56-3.368.026-2.152.236-6.133-3.544-6.139zm.529 3.405h.013c.213 0 .396.062.584.198.19.135.33.332.438.533.105.259.158.459.166.724 0-.02.006-.04.006-.06v.105a.086.086 0 01-.004-.021l-.004-.024a1.807 1.807 0 01-.15.706.953.953 0 01-.213.335.71.71 0 00-.088-.042c-.104-.045-.198-.064-.284-.133a1.312 1.312 0 00-.22-.066c.05-.06.146-.133.183-.198.053-.128.082-.264.088-.402v-.02a1.21 1.21 0 00-.061-.4c-.045-.134-.101-.2-.183-.333-.084-.066-.167-.132-.267-.132h-.016c-.093 0-.176.03-.262.132a.8.8 0 00-.205.334 1.18 1.18 0 00-.09.4v.019c.002.089.008.179.02.267-.193-.067-.438-.135-.607-.202a1.635 1.635 0 01-.018-.2v-.02a1.772 1.772 0 01.15-.768c.082-.22.232-.406.43-.533a.985.985 0 01.594-.2zm-2.962.059h.036c.142 0 .27.048.399.135.146.129.264.288.344.465.09.199.14.4.153.667v.004c.007.134.006.2-.002.266v.08c-.03.007-.056.018-.083.024-.152.055-.274.135-.393.2.012-.09.013-.18.003-.267v-.015c-.012-.133-.04-.2-.082-.333a.613.613 0 00-.166-.267.248.248 0 00-.183-.064h-.021c-.071.006-.13.04-.186.132a.552.552 0 00-.12.27.944.944 0 00-.023.33v.015c.012.135.037.2.08.334.046.134.098.2.166.268.01.009.02.018.034.024-.07.057-.117.07-.176.136a.304.304 0 01-.131.068 2.62 2.62 0 01-.275-.402 1.772 1.772 0 01-.155-.667 1.759 1.759 0 01.08-.668 1.43 1.43 0 01.283-.535c.128-.133.26-.2.418-.2zm1.37 1.706c.332 0 .733.065 1.216.399.293.2.523.269 1.052.468h.003c.255.136.405.266.478.399v-.131a.571.571 0 01.016.47c-.123.31-.516.643-1.063.842v.002c-.268.135-.501.333-.775.465-.276.135-.588.292-1.012.267a1.139 1.139 0 01-.448-.067 3.566 3.566 0 01-.322-.198c-.195-.135-.363-.332-.612-.465v-.005h-.005c-.4-.246-.616-.512-.686-.71-.07-.268-.005-.47.193-.6.224-.135.38-.271.483-.336.104-.074.143-.102.176-.131h.002v-.003c.169-.202.436-.47.839-.601.139-.036.294-.065.466-.065zm2.8 2.142c.358 1.417 1.196 3.475 1.735 4.473.286.534.855 1.659 1.102 3.024.156-.005.33.018.513.064.646-1.671-.546-3.467-1.089-3.966-.22-.2-.232-.335-.123-.335.59.534 1.365 1.572 1.646 2.757.13.535.16 1.104.021 1.67.067.028.135.06.205.067 1.032.534 1.413.938 1.23 1.537v-.043c-.06-.003-.12 0-.18 0h-.016c.151-.467-.182-.825-1.065-1.224-.915-.4-1.646-.336-1.77.465-.008.043-.013.066-.018.135-.068.023-.139.053-.209.064-.43.268-.662.669-.793 1.187-.13.533-.17 1.156-.205 1.869v.003c-.02.334-.17.838-.319 1.35-1.5 1.072-3.58 1.538-5.348.334a2.645 2.645 0 00-.402-.533 1.45 1.45 0 00-.275-.333c.182 0 .338-.03.465-.067a.615.615 0 00.314-.334c.108-.267 0-.697-.345-1.163-.345-.467-.931-.995-1.788-1.521-.63-.4-.986-.87-1.15-1.396-.165-.534-.143-1.085-.015-1.645.245-1.07.873-2.11 1.274-2.763.107-.065.037.135-.408.974-.396.751-1.14 2.497-.122 3.854a8.123 8.123 0 01.647-2.876c.564-1.278 1.743-3.504 1.836-5.268.048.036.217.135.289.202.218.133.38.333.59.465.21.201.477.335.876.335.039.003.075.006.11.006.412 0 .73-.134.997-.268.29-.134.52-.334.74-.4h.005c.467-.135.835-.402 1.044-.7zm2.185 8.958c.037.6.343 1.245.882 1.377.588.134 1.434-.333 1.791-.765l.211-.01c.315-.007.577.01.847.268l.003.003c.208.199.305.53.391.876.085.4.154.78.409 1.066.486.527.645.906.636 1.14l.003-.007v.018l-.003-.012c-.015.262-.185.396-.498.595-.63.401-1.746.712-2.457 1.57-.618.737-1.37 1.14-2.036 1.191-.664.053-1.237-.2-1.574-.898l-.005-.003c-.21-.4-.12-1.025.056-1.69.176-.668.428-1.344.463-1.897.037-.714.076-1.335.195-1.814.12-.465.308-.797.641-.984l.045-.022zm-10.814.049h.01c.053 0 .105.005.157.014.376.055.706.333 1.023.752l.91 1.664.003.003c.243.533.754 1.064 1.189 1.637.434.598.77 1.131.729 1.57v.006c-.057.744-.48 1.148-1.125 1.294-.645.135-1.52.002-2.395-.464-.968-.536-2.118-.469-2.857-.602-.369-.066-.61-.2-.723-.4-.11-.2-.113-.602.123-1.23v-.004l.002-.003c.117-.334.03-.752-.027-1.118-.055-.401-.083-.71.043-.94.16-.334.396-.4.69-.533.294-.135.64-.202.915-.47h.002v-.002c.256-.268.445-.601.668-.838.19-.201.38-.336.663-.336zm7.159-9.074c-.435.201-.945.535-1.488.535-.542 0-.97-.267-1.28-.466-.154-.134-.28-.268-.373-.335-.164-.134-.144-.333-.074-.333.109.016.129.134.199.2.096.066.215.2.36.333.292.2.68.467 1.167.467.485 0 1.053-.267 1.398-.466.195-.135.445-.334.648-.467.156-.136.149-.267.279-.267.128.016.034.134-.147.332a8.097 8.097 0 01-.69.468zm-1.082-1.583V5.64c-.006-.02.013-.042.029-.05.074-.043.18-.027.26.004.063 0 .16.067.15.135-.006.049-.085.066-.135.066-.055 0-.092-.043-.141-.068-.052-.018-.146-.008-.163-.065zm-.551 0c-.02.058-.113.049-.166.066-.047.025-.086.068-.14.068-.05 0-.13-.02-.136-.068-.01-.066.088-.133.15-.133.08-.031.184-.047.259-.005.019.009.036.03.03.05v.02h.003z"/></svg>'

def nice_date(iso):
    y, m, d = (int(x) for x in iso.split("-"))
    return f"{d} {MONTHS[m - 1]} {y}"


VERSION = json.loads((OUT / "version.json").read_text(encoding="utf-8"))
LOG = json.loads((OUT / "changelog.json").read_text(encoding="utf-8"))
VER = VERSION["version"]
UPDATED = nice_date(VERSION.get("date") or LOG[0]["date"])
SIZE = f"{(OUT / EXE).stat().st_size / 1_000_000:.1f} MB"


def asset_v(name):
    return hashlib.sha256((OUT / "assets" / name).read_bytes()).hexdigest()[:10]


# ---------------------------------------------------------------- page frame

NAV = [("/features/", "Features"), ("/safety/", "Is it allowed?"), ("/patch-notes/", "Patch notes")]


def header(path):
    links = "".join(f'<a href="{h}"{" aria-current=\"page\"" if path == h else ""}>{t}</a>' for h, t in NAV)
    dl_cur = ' aria-current="page"' if path == "/download/" else ""
    return f"""<header class="top"><div class="wrap">
<a class="brand" href="/"><img src="/icon.png" alt="" width="32" height="32">FLOPPA <span>CROSSHAIR</span></a>
<nav aria-label="Main">{links}</nav>
<a class="top-dl" href="/download/"{dl_cur}>Download</a>
</div></header>"""


FOOTER = f"""<footer class="foot"><div class="wrap">
<div id="kf-footer" data-by="Made by" data-links="Legal imprint|{IMPRINT};Privacy|/privacy/;Terms|/legal/;Source code|{GITHUB}" data-note="Only official download: floppacrosshair.pages.dev. Not affiliated with any game or game studio."></div>
</div></footer>
<script src="/assets/kf-footer.js?v={asset_v('kf-footer.js')}" defer></script>
<script src="/now/count.js" defer></script>"""   # 2026-12-14 (Kian): the short shared footer; the other sites are one click away through @KianFloppa


def breadcrumbs(path, name):
    return {"@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": [
        {"@type": "ListItem", "position": 1, "name": "Floppa Crosshair", "item": HOST + "/"},
        {"@type": "ListItem", "position": 2, "name": name, "item": HOST + path}]}


PAGES = {}


def page(path, title, desc, main, crumb=None, ld=None, noindex=False, extra_head=""):
    assert len(title) <= 70, title
    assert 50 <= len(desc) <= 160, (path, len(desc))
    canonical = HOST + path
    lds = list(ld or [])
    if crumb:
        lds.append(breadcrumbs(path, crumb))
    ld_html = "".join(f'<script type="application/ld+json">{json.dumps(x, ensure_ascii=False)}</script>\n' for x in lds)
    robots = '<meta name="robots" content="noindex">\n' if noindex else ""
    PAGES[path] = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(desc)}">
{robots}<link rel="canonical" href="{canonical}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Floppa Crosshair">
<meta property="og:title" content="{e(title)}">
<meta property="og:description" content="{e(desc)}">
<meta property="og:url" content="{canonical}">
<meta property="og:image" content="{HOST}/assets/og.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Floppa Crosshair: a crosshair overlay for FPS games">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#1a1d21">
<link rel="icon" type="image/png" href="/favicon.png">
<link rel="preload" href="/fonts/chakra-petch-latin-700-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/fonts/atkinson-hyperlegible-latin-400-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/assets/site.css?v={asset_v('site.css')}">
<link rel="stylesheet" href="/assets/kf-footer.css?v={asset_v('kf-footer.css')}">
{extra_head}{ld_html}</head>
<body>
<a class="skip" href="#main">Skip to content</a>
{header(path)}
<main id="main">
{main}
</main>
{FOOTER}
</body>
</html>
"""


# ---------------------------------------------------------------- pages

AUTHOR = {"@type": "Person", "name": "KianFloppa", "url": "https://kianfloppa.pages.dev/"}
SHORT = "Free crosshair overlay for FPS games on Windows: lines, dot, circle and outline, profiles and share codes, exactly centered. It never touches the game."
APP_LD = {
    "@context": "https://schema.org", "@type": "SoftwareApplication", "name": "Floppa Crosshair",
    "description": SHORT, "applicationCategory": "GameApplication", "operatingSystem": "Windows 10, Windows 11",
    "softwareVersion": VER, "datePublished": "2026-12-13", "dateModified": VERSION.get("date", ""),
    "downloadUrl": HOST + "/download/", "fileSize": SIZE, "isAccessibleForFree": True,
    "license": "https://opensource.org/license/mit", "sameAs": [GITHUB],
    "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"}, "author": AUTHOR,
    "url": HOST + "/", "image": HOST + "/assets/og.png",
}
SITE_LD = {"@context": "https://schema.org", "@type": "WebSite", "name": "Floppa Crosshair", "url": HOST + "/", "author": AUTHOR}

WARN_GAMES = """<div class="warn">
<h2>Some games may not allow it</h2>
<p>Floppa Crosshair never touches a game: it is a see-through window on top of your screen, like the Discord or Steam overlay. But some games, leagues and tournaments forbid crosshair overlays in their own rules, whatever the overlay does. <b>Check a game's rules before you use it there.</b> You use it at your own risk.</p>
<p class="muted"><a href="/safety/">How it works and why anti-cheat has nothing to detect</a></p>
</div>"""


def crosshair_svg(size=220):
    c = size / 2
    arms = "".join(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1"/>' for x, y, w, h in (
        (c - 3, c - 46, 6, 34), (c - 3, c + 12, 6, 34), (c - 46, c - 3, 34, 6), (c + 12, c - 3, 34, 6)))
    return (f'<svg class="xh" viewBox="0 0 {size} {size}" width="{size}" height="{size}" aria-hidden="true">'
            f'<g fill="none" stroke="#000" stroke-width="4" opacity=".85">{arms.replace("<rect", "<rect fill=\"#000\"")}</g>'
            f'<g fill="#00dc5a">{arms}</g><rect x="{c - 3}" y="{c - 3}" width="6" height="6" fill="#00dc5a" stroke="#000" stroke-width="2"/>'
            f'<circle cx="{c}" cy="{c}" r="78" fill="none" stroke="#00dc5a" stroke-width="2" opacity=".35"/></svg>')


def home():
    rows = [("on", "Cross, 4 arms", "length 12, thickness 6, gap 6"), ("on", "Outline", "2 px black, visible on any background"),
            ("on", "Center dot", "square, 6 px"), ("", "Circle", "off"), ("on", "Show / hide hotkey", "F8, works in game")]
    rows_html = "".join(f'<li class="{c}"><span class="switch"></span><span class="row-name">{e(n)}<span class="row-state">{e(s)}</span></span></li>' for c, n, s in rows)
    main = f"""<div class="wrap hero">
<div class="hero-text">
<h1>Your crosshair. On&nbsp;every&nbsp;game.</h1>
<p class="lede">Floppa Crosshair draws a crosshair of your own over any game in borderless or windowed mode: lines, dot, circle and outline in any size and color, exactly in the center at any resolution. It's a separate see-through window, so it never touches the game, and it costs no FPS.</p>
<div class="hero-cta"><a class="btn-dl" href="/download/">{WIN_SVG}Download for Windows</a> <a class="btn-src" href="{GITHUB}" rel="noopener"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>Source code</a></div>
<div class="open"><span>Open source, MIT license</span><span>No account, no ads</span><span>Never touches the game</span></div>
<p class="meta">Version {VER}, updated {UPDATED}. One file, {SIZE}, no installer. Some games may not allow crosshair overlays: check their rules.</p>
</div>
<div class="app" aria-label="Preview of a crosshair made with Floppa Crosshair">
<div class="app-bar"><img src="/icon.png" alt="" width="18" height="18">Floppa Crosshair</div>
<div class="scene">{crosshair_svg()}</div>
<ul class="app-rows">{rows_html}</ul>
</div>
</div>
<div class="wrap"><div class="facts">
<a class="fact" href="/features/#look"><b>Make it yours</b><span>Cross or X, any arm on or off, length, thickness, gap, dot, circle, outline and color with opacity. Seven presets to start from.</span></a>
<a class="fact" href="/safety/"><b>Never touches the game</b><span>No injection, no game memory, no hooks. It works like the Discord or Steam overlay.</span></a>
<a class="fact" href="/features/#center"><b>Exactly centered</b><span>The same pixel the game aims at, at any resolution and any Windows scaling, also for windowed games.</span></a>
<a class="fact" href="/features/#codes"><b>Profiles and share codes</b><span>Keep a crosshair per game and share it as a short code that friends paste in.</span></a>
<a class="fact" href="/features/#fps"><b>No FPS cost</b><span>Drawn once when you change it, then Windows shows it. No work per frame.</span></a>
<a class="fact" href="/download/"><b>One small file</b><span>No installer and no account. Your settings stay on your PC.</span></a>
</div></div>
<div class="wrap">{WARN_GAMES}</div>
<div class="wrap"><div class="support">
<p><b>Free, no ads, no account.</b> Made by KianFloppa. Support on Patreon means more time for Floppa Crosshair and my other game projects and content.</p>
<a class="btn-line" href="{PATREON}" rel="noopener">Support on Patreon</a>
</div></div>"""
    page("/", "Floppa Crosshair: free crosshair overlay for FPS games", SHORT, main, ld=[SITE_LD, APP_LD],
         extra_head=f'<meta name="msvalidate.01" content="{BING}">\n')


def download():
    main = f"""<div class="wrap narrow">
<h1>Download Floppa Crosshair</h1>
<div class="dl-card">
<a class="btn-dl" href="/{EXE}" download>{WIN_SVG}Download {EXE}</a>
<p class="meta">Version {VER}, {SIZE}, updated {UPDATED}. For Windows 10 and 11 (64-bit). One file, no installer and no administrator rights.</p>
</div>
{WARN_GAMES}
<div class="warn">
<h2>Windows will probably warn you once</h2>
<p>Floppa Crosshair is new and isn't code-signed yet, because a signing certificate costs money every year. So your browser and Windows SmartScreen may say they don't know it. It's a false alarm, and all of the code is <a href="{GITHUB}" rel="noopener">public on GitHub</a>.</p>
<ol class="steps">
<li>Your browser says the file isn't commonly downloaded: choose <b>Keep</b>.</li>
<li>Windows says <b>Windows protected your PC</b>: click <b>More info</b>, then <b>Run anyway</b>.</li>
<li>Put the file in a folder of your choice (for example Documents) and start it from there.</li>
</ol>
</div>
<h2 class="sub">How to use it</h2>
<ol class="steps">
<li>Start {EXE}. The settings window opens with a live preview; the crosshair already shows in the center of your screen.</li>
<li>Set your game to <b>borderless</b> or <b>windowed</b> fullscreen. In exclusive fullscreen no overlay can show.</li>
<li>Press <b>F8</b> (or the key you chose) to show or hide it, also in game. Closing the settings window keeps only the crosshair running.</li>
</ol>
<h2 class="sub">Stuck? Pick what you see</h2>
<details><summary>Your browser blocked the download</summary>
<p><b>Chrome</b>: press Ctrl+J to open your downloads, open the menu next to {EXE}, choose <b>Keep</b> (it may say <b>Download suspicious file</b>) and confirm.</p>
<p><b>Edge</b>: open the downloads (Ctrl+J), open the menu next to the file, choose <b>Keep</b>, then <b>Show more</b> and <b>Keep anyway</b>.</p>
<p><b>Firefox</b>: open the downloads list at the top right, right-click the file and choose <b>Allow Download</b>.</p>
<p>Only keep the file if you downloaded it from floppacrosshair.pages.dev.</p>
</details>
<details><summary>Windows blocked it</summary>
<p><b>Windows protected your PC</b> (SmartScreen): click <b>More info</b>, then <b>Run anyway</b>. It shows because the app is new and not signed yet.</p>
<p><b>Smart App Control</b> blocked it: the app can't start while Smart App Control is on. Please don't switch Smart App Control off just for this: Windows can't switch it back on later without a reset.</p>
</details>
<details><summary>Your antivirus removed it</summary>
<p><b>Microsoft Defender</b>: open Windows Security, go to <b>Virus &amp; threat protection</b>, then <b>Protection history</b>, open the entry for {EXE} and choose <b>Restore</b> or <b>Allow on device</b>. Other antivirus programs have a quarantine list with a restore button.</p>
</details>
<details><summary>The crosshair doesn't show in my game</summary>
<p>The game is most likely in exclusive fullscreen, which draws over every other window. Switch it to borderless or windowed fullscreen in the game's video settings. If it is a windowed game, turn on <b>Center on the game window</b> in App settings.</p>
</details>
<details id="check"><summary>Check that you got the real file</summary>
<p>Open a command window in your Downloads folder and run <code>certutil -hashfile {EXE} SHA256</code>. The result must be exactly this (version {VER}):</p>
<p><code class="hash">{VERSION["sha256"]}</code></p>
</details>
<p class="small">Everything the app can do is on the <a href="/features/">features page</a>. Every version is in the <a href="/patch-notes/">patch notes</a>.</p>
<p class="small">Floppa Crosshair is free. If it helps you, you can <a href="{PATREON}" rel="noopener">support it on Patreon</a>.</p>
</div>"""
    page("/download/", "Download – Floppa Crosshair",
         f"Download Floppa Crosshair {VER} for Windows for free, and what to click when your browser or SmartScreen warns you about the new app.",
         main, crumb="Download")


def features():
    main = """<div class="wrap narrow prose">
<h1>Features</h1>
<p class="lede">Everything is in one settings window with a pixel-exact preview. Your settings are saved automatically.</p>
<h2 id="look">Make the crosshair</h2>
<ul class="ticks">
<li><b>Lines</b><span>Cross (+) or diagonal (X). Turn each arm on or off, so a T shape works too. Length, thickness 1 to 20 px, gap from -20 to 100, and color with opacity.</span></li>
<li><b>Center dot</b><span>Square or round, with its own size and color.</span></li>
<li><b>Circle</b><span>Radius, thickness and color, for shotgun or spread rings.</span></li>
<li><b>Outline</b><span>1 to 5 px in any color, so the crosshair stays visible on bright and dark backgrounds.</span></li>
<li><b>Presets</b><span>Seven built-in crosshairs to start from.</span></li>
</ul>
<h2 id="codes">Profiles and share codes</h2>
<p>Make as many profiles as you like, for example one per game, and copy, rename or delete them. Every crosshair has a short <code>FC1-...</code> share code: copy it, send it to a friend, and they paste it in with one click.</p>
<h2 id="center">Exactly centered</h2>
<p>The center is the pixel the game aims at, at half the width and half the height of the screen. Everything uses physical pixels, so Windows scaling (125 %, 150 % and more) doesn't shift it. Even line thicknesses sit exactly in the middle; with odd ones the app shows a hint, because the true center of an even resolution lies between two pixels. For windowed games, <b>Center on the game window</b> follows the game's window; it only asks Windows where the window is. The Position section shows the exact center pixel and resolution in use, and you can move the crosshair by X and Y or pick another monitor.</p>
<h2>Hotkey and recording</h2>
<p>A hotkey shows or hides the crosshair from anywhere, also in game. F8 is the default and you can pick another key. <b>Hide from capture</b> keeps the crosshair out of OBS recordings and screenshots if you want your clips without it.</p>
<h2 id="fps">No FPS cost</h2>
<p>The crosshair is drawn once when you change a setting; after that Windows itself shows it, with no work per frame. Closing the settings window leaves only a tiny sleeping window for the crosshair. If another window covers it, it moves back on top, but it never re-sorts the windows just in case, because that can make a borderless game stutter.</p>
<p>Tip for Windows 11: turn on <b>Settings &gt; System &gt; Display &gt; Graphics &gt; Optimizations for windowed games</b>. Then borderless games keep their fastest mode with overlays like this one on top on most modern graphics cards.</p>
<h2>Good to know</h2>
<ul class="ticks">
<li><b>Borderless or windowed only</b><span>In exclusive fullscreen a game draws over every other window, so no overlay can show there.</span></li>
<li><b>One copy at a time</b><span>Starting the app again just brings the open settings window to the front.</span></li>
<li><b>Settings file</b><span>Saved in <code>%APPDATA%\\FloppaCrosshair\\config.json</code> on your PC.</span></li>
<li><b>Some games may not allow it</b><span>Check a game's rules first. See <a href="/safety/">Is it allowed?</a></span></li>
</ul>
</div>"""
    page("/features/", "Features – Floppa Crosshair",
         "Lines, dot, circle and outline, profiles and share codes, exact centering at any resolution and scaling, a hotkey, hide from capture and no FPS cost.",
         main, crumb="Features")


def safety():
    rows = [("Inject a DLL into the game", "No"), ("Read or write game memory", "No"), ("Hook DirectX, Vulkan or OpenGL", "No"),
            ("Hook keyboard or mouse input", "No. The hotkey uses the normal Windows hotkey function"),
            ("Open the game's process", "No. It never even looks for the game"), ("Send fake input", "No")]
    tbl = "".join(f"<tr><td>{e(a)}</td><td>{e(b)}</td></tr>" for a, b in rows)
    main = f"""<div class="wrap narrow prose">
<h1>Is it allowed?</h1>
<p class="lede">Floppa Crosshair is built so that anti-cheat has nothing to detect. But a game's own rules decide what's allowed there, so check them first.</p>
{WARN_GAMES}
<h2>How it works</h2>
<p>The crosshair is a separate, tiny, see-through window that clicks go through, kept on top of your screen. It's drawn over the center of your monitor, the same way the overlays of Discord, OBS or Steam are drawn over a game.</p>
<table class="plain"><thead><tr><th>What cheats do</th><th>Floppa Crosshair</th></tr></thead><tbody>{tbl}</tbody></table>
<h2>In Task Manager</h2>
<p>The app shows as <b>Floppa Crosshair</b> by KianFloppa, with its own icon and version. It doesn't hide behind a fake system name: hiding is what cheats do, and it would make anti-cheat more suspicious, not less.</p>
<h2>What games and tournaments say</h2>
<p>Many games allow overlays like this. Some games, leagues and tournaments don't, and their rules apply no matter how the overlay works. If you aren't sure, look at the game's rules or ask its support before you play ranked or in a tournament with it. You use Floppa Crosshair at your own risk.</p>
<h2>No internet, no data</h2>
<p>The app doesn't connect to the internet at all. It sends nothing anywhere; your settings stay in a file on your PC.</p>
</div>"""
    page("/safety/", "Is it allowed? How Floppa Crosshair works – Floppa Crosshair",
         "Why anti-cheat has nothing to detect in Floppa Crosshair, and why you should still check a game's rules: some games and tournaments forbid crosshair overlays.",
         main, crumb="Is it allowed?")


def patch_notes():
    def item(x, first):
        vid = "v" + x["version"].replace(".", "-")
        return (f'<li id="{vid}"{" class=\"newest\"" if first else ""}><div class="ver">Version {e(x["version"])}'
                f'<small>{nice_date(x["date"]) if x.get("date") else ""}</small></div><p>{e(x["notes"])}</p></li>')
    main = f"""<div class="wrap narrow">
<h1>Patch notes</h1>
<p class="lede">Every version in plain language, newest first. Download the newest version on the <a href="/download/">download page</a>; your settings stay.</p>
<ul class="notes">{"".join(item(x, i == 0) for i, x in enumerate(LOG))}</ul>
</div>"""
    page("/patch-notes/", "Patch notes – Floppa Crosshair",
         f"Every Floppa Crosshair version in plain language, newest first. The latest is version {VER} from {UPDATED}.",
         main, crumb="Patch notes")


def privacy():
    main = f"""<div class="wrap narrow prose">
<h1>Privacy policy</h1>
<p class="lede">No cookies, no tracking, no ads, no accounts, and the app doesn't connect to the internet. Last updated 26 December 2026.</p>
<h2>1. Who is responsible</h2>
<p>KianFloppa, with address and email in the <a href="{IMPRINT}" rel="noopener">legal imprint</a>. You can also write through the <a href="/contact/">contact page</a>.</p>
<h2>2. Hosting</h2>
<p>This website and the download are hosted by Cloudflare, Inc. (San Francisco, USA) with Cloudflare Pages. To deliver a page or a file, Cloudflare processes your IP address, the date and time, the requested address and your browser name. Legal basis: Art. 6(1)(f) GDPR (a working, secure website). Transfers to the USA rely on the EU-US Data Privacy Framework and standard contractual clauses.</p>
<p>Live visitor counter: while a page is open, it keeps a connection to our counter, which holds your country (as Cloudflare reports it) and the page you are on, only in memory. To count each device once per day, a one-way code is made from your IP address, your browser name and a random value that changes every day; the codes are deleted every day at midnight UTC. Kept are only totals: visits per country and day for 30 days, and the most people online at once. No IP address, cookie or identifier is stored. Legal basis: Art. 6(1)(f) GDPR (visitor statistics without personal profiles); you can object under Art. 21 GDPR.</p>
<h2>3. The app</h2>
<p>Floppa Crosshair runs only on your PC. It saves your crosshairs and settings in <code>%APPDATA%\\FloppaCrosshair\\config.json</code>. It doesn't connect to the internet and sends no telemetry, crash reports or anything else.</p>
<h2>4. Links to other sites</h2>
<p>Links to Patreon, Discord, my other sites and the imprint provider send nothing until you click them. Then their own privacy policies apply.</p>
<h2>5. Email</h2>
<p>If you email me, I use your address and message only to answer you (Art. 6(1)(b) or (f) GDPR) and delete them when they're no longer needed.</p>
<h2>6. Your rights</h2>
<p>You have the right to access (Art. 15 GDPR), rectification (Art. 16), erasure (Art. 17), restriction (Art. 18), data portability (Art. 20) and to object (Art. 21). Write to the email address in the legal imprint. You can also complain to a data protection supervisory authority (Art. 77 GDPR).</p>
</div>"""
    page("/privacy/", "Privacy policy – Floppa Crosshair",
         "Privacy policy of Floppa Crosshair and its website: no cookies, no tracking, and the app doesn't connect to the internet. Settings stay on your PC.",
         main, crumb="Privacy policy")


def legal():
    main = f"""<div class="wrap narrow prose">
<h1>Terms</h1>
<h2>Legal imprint</h2>
<p>The legal imprint (Impressum) of KianFloppa is at <a href="{IMPRINT}" rel="noopener">mein.online-impressum.de/kianfloppa</a>.</p>
<h2>License</h2>
<p>Floppa Crosshair is free and open source under the <a href="{GITHUB}/blob/main/LICENSE" rel="noopener">MIT license</a>: you may use, copy, change and share it, for yourself and on stream; the license text has to stay with it. The only official download is on this site, so please share the link instead of the file. The fonts on this site are under the SIL Open Font License (<a href="/fonts/OFL-chakra-petch.txt">Chakra Petch</a>, <a href="/fonts/OFL-atkinson-hyperlegible.txt">Atkinson Hyperlegible</a>).</p>
<h2>Game rules</h2>
<p>Some games, leagues and tournaments forbid crosshair overlays. Following the rules of the games you play is up to you; see <a href="/safety/">Is it allowed?</a></p>
<h2>Use at your own risk</h2>
<p>Floppa Crosshair is given away for free; liability is limited as far as the law allows, which for a free gift under German law means intent and gross negligence (&sect; 521 BGB). Nothing here limits liability where the law doesn't allow it.</p>
<h2>Trademarks</h2>
<p>Floppa Crosshair is not affiliated with, endorsed by or connected to any game or game studio. Windows is a trademark of Microsoft Corporation. Other names belong to their owners.</p>
<h2>Downloads</h2>
<p>The only official download is on this site. A file from anywhere else may be changed: check it with the SHA-256 value on the <a href="/download/#check">download page</a>.</p>
</div>"""
    page("/legal/", "Terms – Floppa Crosshair",
         "Legal imprint, terms of use, game rules and trademark notes for Floppa Crosshair, the free crosshair overlay for FPS games on Windows.",
         main, crumb="Terms")


def contact():
    main = f"""<div class="wrap narrow prose">
<h1>Contact</h1>
<p class="lede">For problems, questions, press and business.</p>
<div class="two">
<section><h2>Email</h2><p>My email address is on my <a href="{CONTACT}" rel="noopener">main contact page</a> and in the <a href="{IMPRINT}" rel="noopener">legal imprint</a>. I usually reply within a few days.</p></section>
<section><h2>Quick questions</h2><p>Ask in the <a href="{DISCORD}" rel="noopener">Floppa Discord</a>.</p></section>
</div>
<h2>A good bug report has</h2>
<ul class="ticks"><li><b>The Floppa Crosshair version</b><span>It's in the settings window title and on the <a href="/patch-notes/">patch notes</a>.</span></li>
<li><b>Your Windows version</b><span>Press Windows+R, type winver, press Enter.</span></li>
<li><b>The game and its display mode</b><span>Borderless, windowed or exclusive fullscreen, and your resolution and Windows scaling.</span></li>
<li><b>What you saw</b><span>A screenshot helps most (switch off Hide from capture first).</span></li></ul>
<p class="small">What happens with your email is in the <a href="/privacy/">privacy policy</a>.</p>
</div>"""
    page("/contact/", "Contact – Floppa Crosshair",
         "Contact KianFloppa about Floppa Crosshair: email for problems, press and business, the Floppa Discord for quick questions, and what a good report needs.",
         main, crumb="Contact")


def not_found():
    main = """<div class="wrap narrow"><h1>Page not found</h1>
<p class="lede">This address doesn't exist (any more). The site has a <a href="/download/">download page</a>, the <a href="/features/">features</a> and <a href="/safety/">Is it allowed?</a></p></div>"""
    page("/404/", "Page not found – Floppa Crosshair",
         "This page of the Floppa Crosshair website doesn't exist. Go to the download page, the features or how it works.",
         main, noindex=True)


# ---------------------------------------------------------------- files around the pages

def write(rel, data):
    p = OUT / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    b = data.encode("utf-8") if isinstance(data, str) else data
    if not p.exists() or p.read_bytes() != b:
        p.write_bytes(b)


def icons():
    from PIL import Image
    raw = (ROOT / "assets" / "icon256.rgba").read_bytes()
    src = Image.frombytes("RGBA", (256, 256), raw)
    for name, size in (("icon.png", 128), ("favicon.png", 48)):
        buf = io.BytesIO()
        src.resize((size, size), Image.LANCZOS).save(buf, "PNG")
        write(name, buf.getvalue())


def og_image():
    from fontTools.ttLib import TTFont
    from PIL import Image, ImageDraw, ImageFont

    def font(name, size):
        f = TTFont(str(OUT / "fonts" / name))
        f.flavor = None
        b = io.BytesIO()
        f.save(b)
        b.seek(0)
        return ImageFont.truetype(b, size)
    img = Image.new("RGB", (1200, 630), "#1a1d21")
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, 1200, 8], fill="#00dc5a")
    icon = Image.open(OUT / "icon.png").convert("RGBA").resize((96, 96), Image.LANCZOS)
    img.paste(icon, (80, 92), icon)
    big = font("chakra-petch-latin-700-normal.woff2", 64)
    d.text((196, 104), "FLOPPA", font=big, fill="#eceef0")
    d.text((196 + d.textlength("FLOPPA ", font=big), 104), "CROSSHAIR", font=big, fill="#00dc5a")
    head = font("chakra-petch-latin-700-normal.woff2", 76)
    d.text((80, 250), "Your crosshair.", font=head, fill="#eceef0")
    d.text((80, 336), "On every game.", font=head, fill="#eceef0")
    body = font("atkinson-hyperlegible-latin-400-normal.woff2", 34)
    d.text((80, 470), "Free overlay, exactly centered, never touches the game.", font=body, fill="#a3abb4")
    d.text((80, 520), "floppacrosshair.pages.dev", font=font("atkinson-hyperlegible-latin-700-normal.woff2", 34), fill="#5dfc9b")
    cx, cy = 1010, 330  # the crosshair itself, outlined
    for (x0, y0, x1, y1) in ((cx - 3, cy - 64, cx + 3, cy - 16), (cx - 3, cy + 16, cx + 3, cy + 64), (cx - 64, cy - 3, cx - 16, cy + 3), (cx + 16, cy - 3, cx + 64, cy + 3), (cx - 4, cy - 4, cx + 4, cy + 4)):
        d.rectangle([x0 - 2, y0 - 2, x1 + 2, y1 + 2], fill="#000000")
        d.rectangle([x0, y0, x1, y1], fill="#00dc5a")
    buf = io.BytesIO()
    img.save(buf, "PNG")
    write("assets/og.png", buf.getvalue())


HEADERS = """# Security headers (same rules as the other KianFloppa sites: SECURITY.md in floppatreasure-site).
# No scripts on this site at all, so script-src stays 'self' only.
/*
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-src 'none'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'; upgrade-insecure-requests
  X-Frame-Options: SAMEORIGIN
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=(), serial=(), bluetooth=(), interest-cohort=(), browsing-topics=()
  Cross-Origin-Opener-Policy: same-origin-allow-popups
  X-Permitted-Cross-Domain-Policies: none

/version.json
  Cache-Control: no-cache, no-store, must-revalidate
/FloppaCrosshair.exe
  Cache-Control: no-cache
  Content-Type: application/vnd.microsoft.portable-executable
"""


def sitemap_and_more():
    lm_path = ROOT / "tools" / "site_lastmod.json"
    lm = json.loads(lm_path.read_text()) if lm_path.exists() else {}
    urls = []
    for path, htm in sorted(PAGES.items()):
        if path == "/404/":
            continue
        h = hashlib.sha256(htm.encode()).hexdigest()
        old = lm.get(path) or {}
        if old.get("hash") != h:
            lm[path] = {"hash": h, "date": TODAY.isoformat()}
        urls.append(f"<url><loc>{HOST}{path}</loc><lastmod>{lm[path]['date']}</lastmod></url>")
    lm_path.write_text(json.dumps(lm, indent=1, sort_keys=True) + "\n")
    write("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' + "\n".join(urls) + "\n</urlset>\n")
    write("robots.txt", f"User-agent: *\nAllow: /\nDisallow: /api/\n\nSitemap: {HOST}/sitemap.xml\n")
    write(INDEXNOW_KEY + ".txt", INDEXNOW_KEY)
    write(GOOGLE_FILE, "google-site-verification: " + GOOGLE_FILE)
    write("llms.txt", f"# Floppa Crosshair\n\n> {SHORT}\n\nVersion {VER}, updated {UPDATED}. Free, Windows 10 and 11. Some games, leagues and tournaments forbid crosshair overlays: check their rules.\n\n"
          f"- [Download]({HOST}/download/)\n- [Features]({HOST}/features/)\n- [Is it allowed? How it works]({HOST}/safety/)\n- [Patch notes]({HOST}/patch-notes/)\n- [Privacy policy]({HOST}/privacy/)\n")
    write(".well-known/security.txt", f"Contact: {CONTACT}\nExpires: {(TODAY + datetime.timedelta(days=365)).isoformat()}T00:00:00.000Z\nPreferred-Languages: en, de\nCanonical: {HOST}/.well-known/security.txt\n")
    write("_headers", HEADERS)


def main():
    (OUT / "assets").mkdir(parents=True, exist_ok=True)
    write("assets/site.css", (SRC / "site.css").read_text(encoding="utf-8"))
    for f in ("kf-footer.css", "kf-footer.js"):   # 2026-12-14: the shared footer (its only script)
        write("assets/" + f, (SRC / f).read_text(encoding="utf-8"))
    icons()
    og_image()
    home(); download(); features(); safety(); patch_notes(); privacy(); legal(); contact(); not_found()
    for path, htm in PAGES.items():
        write("404.html" if path == "/404/" else (path.strip("/") + "/index.html" if path != "/" else "index.html"), htm)
    sitemap_and_more()
    print(f"site: {len(PAGES)} pages, version {VER}, {SIZE}")


if __name__ == "__main__":
    main()
