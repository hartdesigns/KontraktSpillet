#!/bin/bash
# Tager App Store-skærmbilleder til iPhone (6,9") fra den rigtige app i simulatoren.
#
# Bygger appen, laver en demo-kopi pr. scene (samme app, men game.html får et
# autopilot-script, der bruger spillets egne funktioner) og lægger billederne i
# ../Screenshots/iphone-69-*.png.
#
# Bruger sin egen simulator og sletter den igen — andre simulatorer røres ikke.
set -euo pipefail
cd "$(dirname "$0")/.."
export DEVELOPER_DIR="${DEVELOPER_DIR:-$(ls -d /Applications/Xcode*.app | head -1)/Contents/Developer}"

OUT="$PWD/Screenshots"; mkdir -p "$OUT"
BUNDLE=dk.hartdesigns.kontraktkontoret
SCENES="${*:-1-titel 2-kunde 3-kontrakt 4-stempel 5-butik 6-indret}"   # eller kun de scener, der gives som argumenter
WORK=$(mktemp -d); SIM=
cleanup() { [ -z "$SIM" ] || xcrun simctl delete "$SIM" || true; rm -rf "$WORK"; }
trap cleanup EXIT

echo "== Bygger =="
xcodebuild build -project Kontraktkontoret.xcodeproj -target Kontraktkontoret -configuration Release \
  -sdk iphonesimulator SYMROOT="$WORK/build" OBJROOT="$WORK/obj" CODE_SIGNING_ALLOWED=NO > "$WORK/log.txt" 2>&1 \
  || { tail -30 "$WORK/log.txt"; exit 1; }
APP="$WORK/build/Release-iphonesimulator/Kontraktkontoret.app"

python3 - "$APP" "$WORK" $SCENES <<'EOF'
import json, shutil, subprocess, sys
app, work, scenes = sys.argv[1], sys.argv[2], sys.argv[3:]
html = open(app + "/game.html", encoding="utf-8").read()

place = {"H1": "plakat", "H2": "lys", "S1": "kaktus", "S3": "bamse", "D1": "kop", "D3": "plante", "D5": "kugle"}
save = {"money": 640, "earned": 2140, "owned": list(place.values()), "place": place,
        "day": 5, "cleared": 4, "name": "", "contracts": 12}
best = {"day": 4, "money": 640, "stars": 9, "earned": 2140}
# Fast tilfældighed, så billederne bliver ens hver gang
before = """<script>
(function(){var s=%d;Math.random=function(){s=(s*16807)%%2147483647;return (s-1)/2147483646}})();
localStorage.setItem('kontraktkontoret-save',%s);localStorage.setItem('kontraktkontoret-best',%s);
</script>"""
start = "game.startDay(5,640);game.openDesk();"
fill = "var c=game.state.customers[0].correct;"
steps = {
    "1-titel": [],
    "2-kunde": [(800, start)],
    "3-kontrakt": [(800, start), (3200, fill + "game.setState({form:Object.assign(game.emptyForm(),{name:c.name})});game.phoneGo(1);")],
    "4-stempel": [(800, start), (3200, fill + "game.setState({form:Object.assign({},c)});game.phoneGo(5);"),
                  (3600, "game.sign();"), (5400, "game.send();")],
    "5-butik": [(800, "game.openShop();")],
    "6-indret": [(800, "game.openDecorate();"), (1400, "game.pickItem('kaktus');")],
}
for n in scenes:
    sv = dict(save)
    if n == "5-butik":  # færre ting på kontoret, så man kan se "Køb"-knapperne
        sv["owned"] = ["kop", "bamse"]; sv["place"] = {"D1": "kop", "S3": "bamse"}
    js = "<script>\n" + "".join("setTimeout(function(){%s},%d);\n" % (code, ms) for ms, code in steps[n]) + "</script>\n</body>"
    assert html.count("</body>") == 1 and html.count("<head>") == 1
    page = html.replace("<head>", "<head>" + before % (4711, json.dumps(json.dumps(sv)), json.dumps(json.dumps(best))))
    page = page.replace("</body>", js)
    d = f"{work}/{n}.app"
    shutil.copytree(app, d)
    open(d + "/game.html", "w", encoding="utf-8").write(page)
    subprocess.run(["codesign", "-s", "-", "--force", d], check=True, capture_output=True)
EOF

echo "== Simulator =="
RT=$(xcrun simctl list runtimes | grep -oE 'com.apple.CoreSimulator.SimRuntime.iOS[-0-9]+' | tail -1)
SIM=$(xcrun simctl create KS-Skaermbilleder "${IPHONE_TYPE:-com.apple.CoreSimulator.SimDeviceType.iPhone-17-Pro-Max}" "$RT")
xcrun simctl bootstatus "$SIM" -b > /dev/null
xcrun simctl spawn "$SIM" defaults write -g AppleLanguages -array da
xcrun simctl spawn "$SIM" defaults write -g AppleLocale da_DK
xcrun simctl status_bar "$SIM" override --time 9:41 --batteryState charged --batteryLevel 100 --wifiBars 3 --cellularBars 4 --operatorName ""

first=1
for n in $SCENES; do
  xcrun simctl install "$SIM" "$WORK/$n.app"
  [ $first = 0 ] || { xcrun simctl launch "$SIM" $BUNDLE > /dev/null; sleep 15; first=0; }  # første start er langsom
  xcrun simctl launch --terminate-running-process "$SIM" $BUNDLE > /dev/null
  case $n in 4-*) sleep 16;; *) sleep 7;; esac
  xcrun simctl io "$SIM" screenshot "$OUT/iphone-69-$n.png" > /dev/null 2>&1
done
sips -g pixelWidth -g pixelHeight -g hasAlpha "$OUT"/iphone-69-*.png
