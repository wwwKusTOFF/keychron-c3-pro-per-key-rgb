"""Собирает сайт в docs/ из текстов на пяти языках: python site/build.py"""
import json
from html import escape as h
from pathlib import Path

BASE = "https://kiryacherkasov90-netizen.github.io/keychron-c3-pro-per-key-rgb/"
REPO = "https://github.com/kiryacherkasov90-netizen/keychron-c3-pro-per-key-rgb"
EXE = REPO + "/releases/latest/download/keychorn.exe"
DOCS = Path(__file__).resolve().parent.parent / "docs"

# Порядок: код, имя языка, папка, картинка, документация.
LANGS = [
    ("en", "English", "", "colors-en.png", ""),
    ("uk", "Українська", "uk/", "colors-uk.png", ""),
    ("es", "Español", "es/", "colors-es.png", ""),
    ("pl", "Polski", "pl/", "colors-pl.png", ""),
    ("ru", "Русский", "ru/", "colors.png", ".ru"),
]

T = {
"en": dict(
    title="Keychron C3 Pro RGB: a colour for every key",
    desc="Free Windows app and QMK firmware for the Keychron C3 Pro ANSI RGB. Set the colour of each key, light up key presses, save layouts in the keyboard.",
    h1="Keychron C3 Pro: a colour for every key",
    lead="A free Windows tray app and open firmware. Paint each of the 87 keys and the side lights, and make key presses glow.",
    get="Download for Windows", code="Source on GitHub", try_="Click the keys: the more often you press, the hotter they get.",
    what="What you can do",
    items=[("Paint keys one by one", "Pick a colour and click keys, or drag across several. Select groups such as WASD, arrows or digits."),
           ("Take a colour from a key", "The picker copies the exact colour of any key. Your own colours stay in the palette."),
           ("Make key presses react", "Flash, wave, glow, a run along the row, or heat that spreads to the keys around."),
           ("Keep it in the keyboard", "Colours and reactions are stored in the keyboard and work without the app.")],
    shot="The key colour window",
    fit="Will it fit my keyboard?",
    yes="Yes: Keychron C3 Pro ANSI RGB, wired, 87 keys, coloured backlight. In Device Manager it shows VID_3434&PID_0433.",
    no="No: C3 Pro Red, 8K, ISO, JIS and all other models. Do not flash this firmware to them.",
    how="How to install",
    steps=["Download keychorn.exe and run it. Nothing to install. Effects, colour and brightness work on the stock firmware too.",
           "For per-key colours and reactions, flash the keychorn firmware. The guide also covers going back to the stock one.",
           "Open the window from the tray, paint the keys and press “Show on keyboard”."],
    guide="Firmware guide",
    risk="The firmware has been flashed on one keyboard so far. You install it at your own risk; it may affect the warranty and it resets key bindings. The app is not digitally signed, so Windows may show a warning.",
    foot="Unofficial project, not affiliated with Keychron. Free software, GPL-2.0-or-later."),
"uk": dict(
    title="Keychron C3 Pro RGB: свій колір для кожної клавіші",
    desc="Безкоштовна програма для Windows і прошивка QMK для клавіатури Keychron C3 Pro ANSI RGB. Налаштування підсвітки кожної клавіші, реакція на натискання, збереження в клавіатурі.",
    h1="Keychron C3 Pro: свій колір для кожної клавіші",
    lead="Безкоштовна програма в треї Windows і відкрита прошивка. Розфарбуйте кожну з 87 клавіш і бокові вогні та додайте світлову реакцію на натискання.",
    get="Завантажити для Windows", code="Код на GitHub", try_="Клацайте по клавішах: що частіше натискаєте, то сильніше вони розжарюються.",
    what="Що можна зробити",
    items=[("Фарбувати клавіші окремо", "Виберіть колір і клацайте по клавішах або проведіть по кількох. Є групи: WASD, стрілки, цифри."),
           ("Узяти колір із клавіші", "Піпетка копіює точний колір будь-якої клавіші. Свої кольори зберігаються в палітрі."),
           ("Оживити натискання", "Спалах, хвиля, сяйво, рух уздовж ряду або жар, що гріє сусідні клавіші."),
           ("Зберегти в клавіатурі", "Кольори й реакції зберігаються в клавіатурі та працюють без програми.")],
    shot="Вікно кольорів клавіш",
    fit="Чи підійде моїй клавіатурі?",
    yes="Так: Keychron C3 Pro ANSI RGB, дротова, 87 клавіш, кольорова підсвітка. У диспетчері пристроїв має бути VID_3434&PID_0433.",
    no="Ні: C3 Pro Red, 8K, ISO, JIS та всі інші моделі. Не записуйте на них цю прошивку.",
    how="Як установити",
    steps=["Завантажте keychorn.exe і запустіть. Встановлювати нічого не треба. Ефекти, колір і яскравість працюють і на заводській прошивці.",
           "Для своїх кольорів і реакцій запишіть прошивку keychorn. В інструкції є й повернення до заводської.",
           "Відкрийте вікно з трея, розфарбуйте клавіші й натисніть «Показати на клавіатурі»."],
    guide="Інструкція з прошивки (англійською)",
    risk="Прошивку поки що записано лише на одну клавіатуру. Ви ставите її на свій ризик: це може вплинути на гарантію і скидає призначення клавіш. Програма не має цифрового підпису, тому Windows може показати попередження.",
    foot="Неофіційний проєкт, не пов’язаний із Keychron. Вільна програма, GPL-2.0-or-later."),
"es": dict(
    title="Keychron C3 Pro RGB: un color para cada tecla",
    desc="Programa gratuito para Windows y firmware QMK para el teclado Keychron C3 Pro ANSI RGB. Elige el color de cada tecla, añade reacciones al pulsar y guárdalo en el teclado.",
    h1="Keychron C3 Pro: un color para cada tecla",
    lead="Un programa gratuito para la bandeja de Windows y un firmware abierto. Colorea cada una de las 87 teclas y las luces laterales, y haz que brillen al pulsarlas.",
    get="Descargar para Windows", code="Código en GitHub", try_="Haz clic en las teclas: cuanto más las pulses, más se calientan.",
    what="Qué puedes hacer",
    items=[("Pintar tecla a tecla", "Elige un color y haz clic en las teclas, o arrastra sobre varias. Hay grupos: WASD, flechas, números."),
           ("Tomar el color de una tecla", "El cuentagotas copia el color exacto de cualquier tecla. Tus colores se guardan en la paleta."),
           ("Dar vida a las pulsaciones", "Destello, onda, brillo, recorrido por la fila o calor que pasa a las teclas vecinas."),
           ("Guardarlo en el teclado", "Los colores y las reacciones se guardan en el teclado y funcionan sin el programa.")],
    shot="La ventana de colores",
    fit="¿Sirve para mi teclado?",
    yes="Sí: Keychron C3 Pro ANSI RGB, con cable, 87 teclas y luz de colores. En el Administrador de dispositivos aparece VID_3434&PID_0433.",
    no="No: C3 Pro Red, 8K, ISO, JIS y los demás modelos. No les grabes este firmware.",
    how="Cómo instalarlo",
    steps=["Descarga keychorn.exe y ejecútalo. No hay que instalar nada. Los efectos, el color y el brillo también funcionan con el firmware de fábrica.",
           "Para los colores por tecla y las reacciones, graba el firmware keychorn. La guía explica también cómo volver al de fábrica.",
           "Abre la ventana desde la bandeja, colorea las teclas y pulsa el botón para mostrarlo en el teclado."],
    guide="Guía del firmware (en inglés)",
    risk="Por ahora el firmware se ha grabado en un solo teclado. Lo instalas bajo tu responsabilidad: puede afectar a la garantía y borra la asignación de teclas. El programa no tiene firma digital, así que Windows puede mostrar un aviso.",
    foot="Proyecto no oficial, sin relación con Keychron. Software libre, GPL-2.0-or-later."),
"pl": dict(
    title="Keychron C3 Pro RGB: własny kolor każdego klawisza",
    desc="Darmowy program dla Windows i firmware QMK do klawiatury Keychron C3 Pro ANSI RGB. Ustaw podświetlenie każdego klawisza, reakcję na naciśnięcia i zapisz je w klawiaturze.",
    h1="Keychron C3 Pro: własny kolor każdego klawisza",
    lead="Darmowy program w zasobniku Windows i otwarty firmware. Pokoloruj każdy z 87 klawiszy oraz boczne światła i dodaj reakcję na naciśnięcia.",
    get="Pobierz dla Windows", code="Kod na GitHubie", try_="Klikaj klawisze: im częściej naciskasz, tym mocniej się rozgrzewają.",
    what="Co można zrobić",
    items=[("Malować klawisz po klawiszu", "Wybierz kolor i klikaj klawisze albo przeciągnij po kilku. Są grupy: WASD, strzałki, cyfry."),
           ("Pobrać kolor z klawisza", "Pipeta kopiuje dokładny kolor dowolnego klawisza. Własne kolory zostają w palecie."),
           ("Ożywić naciśnięcia", "Błysk, fala, poświata, ruch wzdłuż rzędu albo żar, który ogrzewa sąsiednie klawisze."),
           ("Zapisać w klawiaturze", "Kolory i reakcje są zapisane w klawiaturze i działają bez programu.")],
    shot="Okno kolorów klawiszy",
    fit="Czy pasuje do mojej klawiatury?",
    yes="Tak: Keychron C3 Pro ANSI RGB, przewodowa, 87 klawiszy, kolorowe podświetlenie. W Menedżerze urządzeń widać VID_3434&PID_0433.",
    no="Nie: C3 Pro Red, 8K, ISO, JIS i wszystkie inne modele. Nie wgrywaj do nich tego firmware.",
    how="Jak zainstalować",
    steps=["Pobierz keychorn.exe i uruchom. Niczego nie trzeba instalować. Efekty, kolor i jasność działają też na fabrycznym firmware.",
           "Aby mieć własne kolory i reakcje, wgraj firmware keychorn. Instrukcja opisuje też powrót do fabrycznego.",
           "Otwórz okno z zasobnika, pokoloruj klawisze i naciśnij przycisk pokazania na klawiaturze."],
    guide="Instrukcja firmware (po angielsku)",
    risk="Firmware wgrano na razie tylko do jednej klawiatury. Instalujesz go na własne ryzyko: może wpłynąć na gwarancję i kasuje przypisania klawiszy. Program nie ma podpisu cyfrowego, więc Windows może pokazać ostrzeżenie.",
    foot="Projekt nieoficjalny, niezwiązany z Keychron. Wolne oprogramowanie, GPL-2.0-or-later."),
"ru": dict(
    title="Keychron C3 Pro RGB: свой цвет для каждой клавиши",
    desc="Бесплатная программа для Windows и прошивка QMK для клавиатуры Keychron C3 Pro ANSI RGB. Настройка подсветки каждой клавиши, реакция на нажатия, хранение в клавиатуре.",
    h1="Keychron C3 Pro: свой цвет для каждой клавиши",
    lead="Бесплатная программа в трее Windows и открытая прошивка. Раскрасьте каждую из 87 клавиш и боковые огни и добавьте световую реакцию на нажатия.",
    get="Скачать для Windows", code="Код на GitHub", try_="Щёлкайте по клавишам: чем чаще нажимаете, тем сильнее они раскаляются.",
    what="Что можно сделать",
    items=[("Красить клавиши по одной", "Выберите цвет и щёлкайте по клавишам или проведите по нескольким. Есть группы: WASD, стрелки, цифры."),
           ("Взять цвет с клавиши", "Пипетка копирует точный цвет любой клавиши. Свои цвета хранятся в палитре."),
           ("Оживить нажатия", "Вспышка, волна, свечение, бег по ряду или жар, который греет соседние клавиши."),
           ("Сохранить в клавиатуре", "Цвета и реакции хранятся в клавиатуре и работают без программы.")],
    shot="Окно цветов клавиш",
    fit="Подойдёт ли моей клавиатуре?",
    yes="Да: Keychron C3 Pro ANSI RGB, проводная, 87 клавиш, цветная подсветка. В диспетчере устройств должно быть VID_3434&PID_0433.",
    no="Нет: C3 Pro Red, 8K, ISO, JIS и все другие модели. Не записывайте на них эту прошивку.",
    how="Как установить",
    steps=["Скачайте keychorn.exe и запустите. Устанавливать ничего не нужно. Эффекты, цвет и яркость работают и на заводской прошивке.",
           "Для своих цветов и реакций запишите прошивку keychorn. В инструкции есть и возврат к заводской.",
           "Откройте окно из трея, раскрасьте клавиши и нажмите «Показать на клавиатуре»."],
    guide="Инструкция по прошивке",
    risk="Прошивка пока записана только на одну клавиатуру. Вы ставите её на свой риск: это может повлиять на гарантию и сбрасывает назначения клавиш. Цифровой подписи у программы нет, поэтому Windows может показать предупреждение.",
    foot="Неофициальный проект, не связан с Keychron. Свободная программа, GPL-2.0-or-later."),
}

CSS = """
:root{color-scheme:dark}*{box-sizing:border-box;min-width:0}
body{margin:0;background:#0a0a26;color:#f1effa;font:17px/1.55 system-ui,"Segoe UI",Roboto,sans-serif;overflow-x:clip}
a{color:inherit}.band{padding:clamp(28px,4.5vw,64px) max(5vw,16px)}.in{max-width:1160px;margin:auto}
nav{display:flex;flex-wrap:wrap;gap:4px 18px;font-size:15px}nav a{padding:10px 0;text-decoration:none;opacity:.75}
nav a:hover,nav a[aria-current]{opacity:1;text-decoration:underline;text-underline-offset:5px}
h1{font-size:clamp(32px,5vw,52px);line-height:1.06;margin:.5em 0 .35em;max-width:17em;text-wrap:balance}
h2{font-size:clamp(25px,3vw,34px);line-height:1.15;margin:0 0 .8em}h3{font-size:19px;margin:0 0 .25em}p{margin:0;max-width:65ch}
.go{display:flex;flex-wrap:wrap;gap:12px;margin:26px 0 34px}.go a{padding:13px 22px;border-radius:8px;text-decoration:none;font-weight:600;border:2px solid #8d86c9}
.go .main{background:#ff4a14;border-color:#ff4a14;color:#170300}a:focus-visible,button:focus-visible{outline:3px solid #fff;outline-offset:3px}
#board{position:relative;width:100%;aspect-ratio:18.5/6.5;background:#05050f;border-radius:1.4vw;padding:0;touch-action:manipulation}
#board button{position:absolute;border:1px solid #ffffff2b;border-radius:.45vw;background:#000028;color:#fff;font:600 clamp(6px,1vw,13px)/1 system-ui,sans-serif;padding:0;overflow:hidden;cursor:pointer}
.note{margin-top:12px;color:#c5bfe8}.warm{background:#7e0a36}.hot{background:#ff4a14;color:#170300}
.four{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,430px),1fr));gap:28px 56px}
.shot{background:#1b1b1b}.shot img{display:block;width:100%;max-width:880px;height:auto;margin:auto}
.two{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,380px),1fr));gap:24px 56px}.two p{font-size:19px}
ol{margin:0 0 26px;padding-left:1.3em;max-width:68ch}li{margin-bottom:12px}.risk{color:#c5bfe8;margin-top:26px}footer{font-size:15px;color:#c5bfe8}
"""

JS = r"""{
const row=(y,x,s)=>s.split(' ').map(k=>{const [t,w=1]=k.split(':');const o={x,y,w:+w,t};x+=o.w;return o}).filter(k=>k.t!='_');
const keys=[...row(0,0,'Esc _ F1 F2 F3 F4 _:.5 F5 F6 F7 F8 _:.5 F9 F10 F11 F12 _:.25 Prt Scr ☀'),
...row(1.25,0,'` 1 2 3 4 5 6 7 8 9 0 - = Back:2 _:.25 Ins Home PgUp'),
...row(2.25,0,'Tab:1.5 Q W E R T Y U I O P [ ] \\:1.5 _:.25 Del End PgDn'),
...row(3.25,0,"Caps:1.75 A S D F G H J K L ; ' Enter:2.25"),
...row(4.25,0,'Shift:2.25 Z X C V B N M , . / Shift:2.75 _:1.25 ↑'),
...row(5.25,0,'Ctrl:1.25 Win:1.25 Alt:1.25 ␣:6.25 Alt:1.25 Win:1.25 Fn:1.25 Ctrl:1.25 _:.25 ← ↓ →')];
const board=document.getElementById('board'),n=keys.length,heat=new Float64Array(n),fuel=new Float64Array(n),links=[];
const ramp=[[0,0,40],[70,0,130],[170,0,50],[255,15,0],[255,130,25]];
keys.forEach((k,i)=>{const b=document.createElement('button');b.type='button';b.textContent=k.t;b.tabIndex=-1;
b.style.cssText=`left:${(k.x+.18)/18.5*100}%;top:${(k.y+.15)/6.5*100}%;width:${(k.w-.09)/18.5*100}%;height:${.91/6.5*100}%`;
b.onpointerdown=()=>{fuel[i]=Math.min(1,fuel[i]+.22);wake()};k.b=b;board.append(b);
for(let j=0;j<i;j++){const q=keys[j],d=Math.hypot(k.x+k.w/2-q.x-q.w/2,(k.y-q.y)*1.1);if(d<2)links.push([i,j,2-d])}});
const paint=()=>keys.forEach((k,i)=>{const v=Math.min(3.999,heat[i]*4),p=v|0,m=v-p;k.b.style.background=`rgb(${ramp[p].map((c,z)=>c+(ramp[p+1][z]-c)*m|0)})`});
let last=0,run=false;
const step=()=>{const d=new Float64Array(n);for(const [a,b,w] of links){const f=(heat[a]-heat[b])*w*.012;d[a]-=f;d[b]+=f}
for(let i=0;i<n;i++){const g=fuel[i]/8;fuel[i]-=g;heat[i]=Math.max(0,Math.min(1,(heat[i]+d[i]+g)*.9945-1e-5))}};
const tick=t=>{let c=0;while(t-last>=20&&c++<10){step();last+=20}if(c>10)last=t;paint();if(heat.some(h=>h>0))requestAnimationFrame(tick);else run=false};
const wake=()=>{if(!run){run=true;last=performance.now();requestAnimationFrame(tick)}};
const at=(t,h)=>heat[keys.findIndex(k=>k.t==t)]=h;at('W',1);at('A',.75);at('S',.95);at('D',.8);at('K',.45);at('↑',.6);for(let i=0;i<30;i++)step();
at('W',1);at('S',.9);paint();
addEventListener('pointerdown',e=>{if(e.target.closest('#board'))wake()},{once:true});
}"""


def page(code, folder, image, docs):
    t, up = T[code], "../" if folder else ""
    url = BASE + folder
    alt = "".join(f'<link rel="alternate" hreflang="{c}" href="{BASE}{f}">\n' for c, _, f, _, _ in LANGS)
    nav = "".join(
        f'<a href="{up + f or "./"}" lang="{c}" hreflang="{c}"{" aria-current=page" if c == code else ""}>{n}</a>'
        for c, n, f, _, _ in LANGS)
    data = {"@context": "https://schema.org", "@type": "SoftwareApplication", "name": "Keychorn",
            "description": t["desc"], "url": url, "downloadUrl": EXE, "inLanguage": code,
            "operatingSystem": "Windows 10", "applicationCategory": "UtilitiesApplication",
            "screenshot": BASE + image, "license": "https://spdx.org/licenses/GPL-2.0-or-later.html",
            "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}}
    items = "".join(f"<div><h3>{h(a)}</h3><p>{h(b)}</p></div>" for a, b in t["items"])
    steps = "".join(f"<li>{h(s)}</li>" for s in t["steps"])
    return f"""<!doctype html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{h(t['title'])}</title>
<meta name="description" content="{h(t['desc'])}">
<link rel="canonical" href="{url}">
{alt}<link rel="alternate" hreflang="x-default" href="{BASE}">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'%3E%3Crect width='8' height='8' rx='2' fill='%23ff4a14'/%3E%3C/svg%3E">
<meta property="og:type" content="website">
<meta property="og:title" content="{h(t['title'])}">
<meta property="og:description" content="{h(t['desc'])}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{BASE}{image}">
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">{json.dumps(data, ensure_ascii=False)}</script>
<style>{CSS}</style>
</head>
<body>
<header class="band"><div class="in">
<nav>{nav}</nav>
<h1>{h(t['h1'])}</h1>
<p>{h(t['lead'])}</p>
<div class="go"><a class="main" href="{EXE}">{h(t['get'])}</a><a href="{REPO}">{h(t['code'])}</a></div>
<div id="board" aria-hidden="true"></div>
<p class="note">{h(t['try_'])}</p>
</div></header>
<main>
<section class="band warm"><div class="in"><h2>{h(t['what'])}</h2><div class="four">{items}</div></div></section>
<section class="band shot"><img src="{up}{image}" width="880" height="690" alt="{h(t['shot'])}" loading="lazy"></section>
<section class="band hot"><div class="in"><h2>{h(t['fit'])}</h2><div class="two"><p>{h(t['yes'])}</p><p>{h(t['no'])}</p></div></div></section>
<section class="band"><div class="in"><h2>{h(t['how'])}</h2><ol>{steps}</ol>
<div class="go" style="margin:0"><a class="main" href="{EXE}">{h(t['get'])}</a><a href="{REPO}/blob/main/firmware/README{docs}.md">{h(t['guide'])}</a></div>
<p class="risk">{h(t['risk'])}</p></div></section>
</main>
<footer class="band"><div class="in"><p>{h(t['foot'])}</p></div></footer>
<script>{JS}</script>
</body>
</html>
"""


for code, _, folder, image, docs in LANGS:
    (DOCS / folder).mkdir(exist_ok=True)
    (DOCS / folder / "index.html").write_text(page(code, folder, image, docs), encoding="utf-8", newline="\n")
urls = "".join(f"<url><loc>{BASE}{f}</loc></url>\n" for _, _, f, _, _ in LANGS)
(DOCS / "sitemap.xml").write_text(
    f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n{urls}</urlset>\n',
    encoding="utf-8", newline="\n")
(DOCS / ".nojekyll").touch()
