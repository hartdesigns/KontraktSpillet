#!/bin/bash
# Tager App Store-skærmbilleder fra den rigtige app i simulatoren.
#
#   Tools/make-screenshots-iphone.sh                        iPhone 6,9", dansk  → Screenshots/iphone-69-*.png
#   SPROG=no Tools/make-screenshots-iphone.sh               iPhone 6,9", norsk  → Screenshots/no/iphone-69-*.png
#   SPROG=sv Tools/make-screenshots-iphone.sh               iPhone 6,9", svensk → Screenshots/sv/iphone-69-*.png
#   SPROG=no ENHED=ipad-13 Tools/make-screenshots-iphone.sh iPad 13" (eller ipad-11)
#
# Bygger appen, laver en demo-kopi pr. scene (samme app, men game.html får et
# autopilot-script, der bruger spillets egne funktioner) og lægger billederne i
# ../Screenshots/iphone-69-*.png.
#
# Bruger sin egen simulator og sletter den igen — andre simulatorer røres ikke.
set -euo pipefail
cd "$(dirname "$0")/.."
export DEVELOPER_DIR="${DEVELOPER_DIR:-$(ls -d /Applications/Xcode*.app | head -1)/Contents/Developer}"

SPROG="${SPROG:-da}"; ENHED="${ENHED:-iphone-69}"
OUT="$PWD/Screenshots"; [ "$SPROG" = da ] || OUT="$OUT/$SPROG"; mkdir -p "$OUT"
case $ENHED in
  iphone-69) TYPE=iPhone-17-Pro-Max; SIZE="2868 1320";;
  ipad-11) TYPE=iPad-Pro-11-inch-M5-12GB; SIZE="2388 1668";;
  ipad-13) TYPE=iPad-Pro-13-inch-M5-12GB; SIZE="2732 2048";;
esac
case $SPROG in no) LANGS="nb da"; LOC=nb_NO;; sv) LANGS="sv da"; LOC=sv_SE;; *) LANGS=da; LOC=da_DK;; esac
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

python3 - "$APP" "$WORK" "$SPROG" $SCENES <<'EOF'
import json, shutil, subprocess, sys
app, work, sprog, scenes = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
html = open(app + "/game.html", encoding="utf-8").read()

place = {"H1": "plakat", "H2": "lys", "S1": "kaktus", "S3": "bamse", "D1": "kop", "D3": "plante", "D5": "kugle"}
save = {"money": 640, "earned": 2140, "owned": list(place.values()), "place": place,
        "day": 5, "cleared": 4, "name": "", "contracts": 12}
best = {"day": 4, "money": 640, "stars": 9, "earned": 2140}
# Fast tilfældighed, så billederne bliver ens hver gang
before = """<script>
(function(){var s=%d;Math.random=function(){s=(s*16807)%%2147483647;return (s-1)/2147483646}})();
localStorage.setItem('kontraktkontoret-sprog','%s');localStorage.setItem('kontraktkontoret-save',%s);localStorage.setItem('kontraktkontoret-best',%s);
</script>"""
start = "game.startDay(5,640);game.openDesk();"
fill = "var c=game.state.customers[0].correct;"
steps = {
    "1-titel": [],
    "2-kunde": [(800, start)],
    "3-kontrakt": [(800, start), (3200, fill + "game.setState({form:Object.assign(game.emptyForm(),innerWidth>500?Object.assign({},c,{price:null}):{name:c.name})});game.phoneGo(1);")],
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
    page = html.replace("<head>", "<head>" + before % (4711, sprog, json.dumps(json.dumps(sv)), json.dumps(json.dumps(best))))
    page = page.replace("</body>", js)
    d = f"{work}/{n}.app"
    shutil.copytree(app, d)
    open(d + "/game.html", "w", encoding="utf-8").write(page)
    subprocess.run(["codesign", "-s", "-", "--force", d], check=True, capture_output=True)
EOF

echo "== Simulator =="
RT=$(xcrun simctl list runtimes | grep -oE 'com.apple.CoreSimulator.SimRuntime.iOS[-0-9]+' | tail -1)
SIM=$(xcrun simctl create "KS-$ENHED" "com.apple.CoreSimulator.SimDeviceType.$TYPE" "$RT")
xcrun simctl bootstatus "$SIM" -b > /dev/null
xcrun simctl spawn "$SIM" defaults write -g AppleLanguages -array $LANGS
xcrun simctl spawn "$SIM" defaults write -g AppleLocale $LOC
xcrun simctl status_bar "$SIM" override --time 9:41 --batteryState charged --batteryLevel 100 --wifiBars 3 --cellularBars 4 --operatorName ""

first=1
for n in $SCENES; do
  xcrun simctl install "$SIM" "$WORK/$n.app"
  [ $first = 0 ] || { xcrun simctl launch "$SIM" $BUNDLE > /dev/null; sleep 15; first=0; }  # første start er langsom
  xcrun simctl launch --terminate-running-process "$SIM" $BUNDLE > /dev/null
  case $n in 4-*) sleep 16;; *) sleep 7;; esac
  xcrun simctl io "$SIM" screenshot "$OUT/$ENHED-$n.png" > /dev/null 2>&1
done
# App Store tager kun imod præcise størrelser (iPad-simulatorerne er et par pixel højere)
for n in $SCENES; do sips -z $SIZE "$OUT/$ENHED-$n.png" > /dev/null; done
sips -g pixelWidth -g pixelHeight -g hasAlpha "$OUT/$ENHED"-*.png
