//! Spillogik: data, kunder, generering og validering.

pub const DAY_START: u8 = 8;
pub const DAY_END: u8 = 16;
pub const DAY_MIN: u32 = 480; // 08:00–16:00
pub const MAX_DAY: u32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Service {
    Hundeluftning,
    Kagebagning,
    Cykelreparation,
    Havearbejde,
    Lektiehjælp,
    Ansigtsmaling,
}

impl Service {
    pub const ALL: [Service; 6] = [
        Service::Hundeluftning,
        Service::Kagebagning,
        Service::Cykelreparation,
        Service::Havearbejde,
        Service::Lektiehjælp,
        Service::Ansigtsmaling,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Service::Hundeluftning => "Hundeluftning",
            Service::Kagebagning => "Kagebagning",
            Service::Cykelreparation => "Cykelreparation",
            Service::Havearbejde => "Havearbejde",
            Service::Lektiehjælp => "Lektiehjælp",
            Service::Ansigtsmaling => "Ansigtsmaling",
        }
    }
    pub fn color(self) -> (f32, f32, f32) {
        match self {
            Service::Hundeluftning => (0.20, 0.72, 0.71),
            Service::Kagebagning => (0.94, 0.36, 0.58),
            Service::Cykelreparation => (1.0, 0.20, 0.30),
            Service::Havearbejde => (0.31, 0.77, 0.49),
            Service::Lektiehjælp => (0.54, 0.43, 1.0),
            Service::Ansigtsmaling => (1.0, 0.61, 0.24),
        }
    }
}

pub const DURATIONS: [&str; 5] = ["1 uge", "2 uger", "3 uger", "1 måned", "3 måneder"];
pub const WEEK_DURATIONS: [&str; 3] = ["1 uge", "2 uger", "3 uger"];
pub fn weeks_of(d: &str) -> u32 {
    match d { "1 uge" => 1, "2 uger" => 2, "3 uger" => 3, _ => 0 }
}

pub const DATES: [&str; 6] = ["2. juni", "5. juni", "9. juni", "12. juni", "16. juni", "20. juni"];
pub const PRICES: [i32; 6] = [50, 100, 150, 200, 250, 300];

pub const FIRST: [&str; 40] = [
    "Maja", "Oskar", "Sofie", "Ahmed", "Freja", "Viggo", "Ella", "Noah", "Liva", "Bent",
    "Alma", "Emil", "Ida", "Karl", "Laura", "Malthe", "Nora", "Otto", "Clara", "Aksel",
    "Asta", "Magnus", "Olivia", "William", "Lærke", "Frida", "Johan", "Esther", "Anton", "Selma",
    "Yasmin", "Mikkel", "Sara", "Tobias", "Agnes", "Rasmus", "Karla", "Victor", "Mathilde", "Ali",
];

pub const LAST: [&str; 34] = [
    "Møller", "Holm", "Lund", "Bakri", "Dahl", "Krag", "Berg", "Friis", "Skov", "Bøg",
    "Jensen", "Nielsen", "Hansen", "Pedersen", "Andersen", "Larsen", "Sørensen", "Rasmussen", "Kjær",
    "Madsen", "Kristensen", "Olsen", "Thomsen", "Poulsen", "Frost", "Vinther", "Mikkelsen", "Bjerre",
    "Lykke", "Koch", "Nørgaard", "Hald", "Yilmaz", "Ibsen",
];

pub const HELLO: [&[&str]; 6] = [
    &[
        "Min hund Pølse har spist mine sokker igen. Han SKAL ud at gå!",
        "Min puddel hedder Hr. Fluffy, og han hader regn. Og sne. Og vind.",
        "Min hund er bange for duer. Og blade. Og sin egen skygge.",
    ],
    &[
        "Min mormor fylder 90! Hun vil have en kage, der er højere end hende.",
        "Skolen holder kagedag, og jeg har lovet 40 cupcakes. Jeg har nul.",
        "Jeg drømte om en regnbuekage med syv lag. Nu skal den laves i virkeligheden.",
    ],
    &[
        "Min cykel siger klonk-klonk-piiiv. Det er vist ikke normalt.",
        "Jeg er punkteret seks gange i denne uge. Det må være en rekord.",
        "Min cykel har kun ét hjul nu. Det andet stak af.",
    ],
    &[
        "Min have er en jungle. I går så jeg en snegl med solbriller.",
        "Mælkebøtterne har taget over. De har lavet deres egen regering.",
        "Mine tomater er blå. Er det normalt? Nej vel.",
    ],
    &[
        "Jeg har brug for hjælp til brøker. Brøker er ikke mine venner.",
        "Jeg skal lære alle Danmarks øer udenad. Der er over 400!",
        "Min matematikbog og jeg er uvenner. Vi taler ikke sammen.",
    ],
    &[
        "Jeg holder tigerfest! Alle gæster skal males som tigre.",
        "Til fastelavn vil jeg være en regnbuedrage med glimmer.",
        "Vi har karneval på skolen, og jeg vil være en jordbær med ansigt.",
    ],
];

pub const CLOSERS: [&str; 8] = [
    "Her er min seddel. Tak for hjælpen!",
    "Sedlen har det hele. Jeg har skrevet med min pæneste skrift!",
    "Tak! Jeg har skrevet det hele ned. Tror jeg.",
    "Her er min bestilling. Jeg har kun spildt lidt kakao på den.",
    "Kig på sedlen — den er lidt krøllet, men den er rigtig.",
    "Min mor hjalp mig med sedlen. Hun er meget grundig.",
    "Sedlen er klar! Jeg har tegnet et hjerte i hjørnet.",
    "Her er sedlen. Jeg venter og vipper med tæerne.",
];

pub const TYPO_LINES: [&str; 5] = [
    "PS: Min lillebror skrev sedlen. Mit navn staves {navn} — {spell}!",
    "Ups, der er en stavefejl på sedlen! Jeg hedder {navn}. Det staves {spell}.",
    "Lillebror brugte den forkerte farve. Det rigtige navn er {navn} — {spell}!",
    "Min hund har tygget i sedlen. Mit navn er {navn}: {spell}!",
    "Hov! Lillebror stavede mit navn forkert. Det er {navn}, altså {spell}!",
];

pub const CHANGE_LINES: [&str; 6] = [
    "Åh, vent! Jeg har skiftet mening — skriv {v} i stedet!",
    "Hmm, min mor siger, det skal være {v}. Kan du rette det?",
    "Nej, vent! {V}. Det er bedre. Helt sikkert. Næsten.",
    "Ups, jeg læste min kalender på hovedet. Det skal være {v}!",
    "Hov, jeg skal til tandlæge den dag. Kan vi starte {v} i stedet?",
    "Vent — min hamster har fødselsdag. Start {v} i stedet!",
];

pub const KAJ_LINES: [&str; 6] = [
    "Psst! Jeg er HELT sikker på, at kunden sagde {v}. Tror jeg.",
    "Hej! Jeg hørte det godt nok: {v}. Jeg har meget store ører.",
    "Skriv {v}! Det sagde kunden. Eller også var det radioen.",
    "Kaj her! Min mavefornemmelse siger {v}. Min mave tager næsten aldrig fejl.",
    "Jeg lurede lidt … det var vist {v}? Jeg har ikke mine briller på.",
    "Tip fra en pro: {v}. Stol på mig, jeg har været her i to uger.",
];

pub const MATH_LINES: [&str; 5] = [
    "Jeg betaler {r} om ugen. Så må du selv regne ud, hvad det bliver i alt!",
    "Prisen er {r} pr. uge. Matematik er ikke min stærke side — er det din?",
    "Jeg giver {r} for hver uge. Hvor meget bliver det så? Du er eksperten!",
    "Det koster {r} om ugen, ikke? Husk at gange med antal uger!",
    "Min mor siger: {r} om ugen, og ikke en krone mere. Hvad bliver det i alt?",
];

pub const YES: [&str; 6] = [
    "FANTASTISK! Jeg giver dig en high-five med begge fødder!",
    "Perfekt! Min guldfisk Gunnar nikker også. Tror jeg.",
    "STEMPEL-TID! Den bedste kontrakt siden tirsdag!",
    "Wow. Jeg er så glad, at mit overskæg krøller helt af sig selv.",
    "Godkendt! Det fejrer jeg med kanelsnegl nummer fjorten.",
    "Perfekt! Du får en guldstjerne. Den er af chokolade.",
];

pub const NO_NAME: [&str; 3] = [
    "Øhh… hvem er “{v}”? Tjek lige stavningen af navnet!",
    "Navnet er stavet som et nys! Tjek bogstaverne.",
    "“{v}”? Det lyder som en kage, ikke som kunden!",
];
pub const NO_SERVICE: [&str; 3] = [
    "Ville kunden virkelig have {v}? Selv min kaffekop ved bedre.",
    "Ydelsen er forkert! Kunden ville ikke have {v}.",
    "Mit overskæg rynker. Det var vist ikke {v}.",
];
pub const NO_DURATION: [&str; 3] = [
    "Varigheden er skæv som mit slips! Hvor længe var det nu?",
    "{V}? Mit ur løb baglæns af skræk!",
    "Hov, varigheden passer ikke. Læs sedlen igen!",
];
pub const NO_DATE: [&str; 3] = [
    "Den dato passer ikke! Min kalender begyndte at græde.",
    "{V}? Den dag holder jeg fri med Gunnar!",
    "Datoen er forkert! Tjek sedlen — og hvad kunden sagde.",
];
pub const NO_PRICE: [&str; 3] = [
    "Prisen er forkert! Min lommeregner begyndte at synge opera.",
    "{V}? Så bliver min sparegris sur!",
    "Hov, prisen driller! Hvad skulle kunden betale?",
];
pub const NO_MATH: [&str; 3] = [
    "Prisen passer ikke! Husk: pris pr. uge gange antal uger.",
    "Regnefejl! Min lommeregner siger noget andet. Gang ugeprisen med antal uger.",
    "Hov! {V} er ikke den samlede pris. Tæl ugerne!",
];
pub const KAJ_NO: [&str; 4] = [
    "Har du lyttet til Kaj igen? Kaj tror også, at pingviner kan flyve.",
    "Aha, Kaj-fælden! Kaj hører kun halvdelen. Den forkerte halvdel.",
    "Kaj har været på spil! Han tror også, at jeg er 25.",
    "Kaj mener det godt. Men Kaj tager fejl. Hver gang.",
];
pub const WAIT_LINES: [&str; 3] = [
    "Vent! Kunden er ikke færdig med at snakke endnu!",
    "Vent på kunden! Jeg kan se, at der er det …",
    "Stop — vent et øjeblik, så slutter kunden sin sætning.",
];

pub const BO_YES: [&str; 5] = ["GODKENDT! Hihihi!", "STEMPEL! Bum-bum!", "JAAA! GODKENDT!", "Hurra-hej-hop!", "Bingo-bango-GODKENDT!"];
pub const BO_NO: [&str; 5] = ["Bææh! RETUR!", "Øv-bøv! RETUR!", "Hov-hov! RETUR!", "Nix pille! RETUR!", "Uh-oh! RETUR!"];

pub const THINK_LINES: [&str; 5] = [
    "Lad os se… lad os se…",
    "Hmmm… hmmmmm…",
    "Aha… aha… AHA…",
    "Jeg tæller lige bogstaverne…",
    "*tager stemplet* …",
];

#[derive(Clone, Debug)]
pub struct Customer {
    pub name: String,
    pub note_name: String,
    pub shape: u8,
    pub body: (f32, f32, f32),
    pub acc: u8,
    pub service: Service,
    pub duration: String,   // values as printed on the note (pre-change)
    pub date: String,
    pub price: i32,
    pub math_rate: Option<i32>,
    pub hello: String,
    pub closer: String,
    pub typo_line: Option<String>,
    pub math_line: Option<String>,
    pub change: Option<Change>,
    pub kaj: Option<Kaj>,
    pub correct: Correct,   // final values (post-change)
}

#[derive(Clone, Debug)]
pub struct Correct {
    pub name: String,
    pub service: Service,
    pub duration: String,
    pub date: String,
    pub price: i32,
}

#[derive(Clone, Debug)]
pub struct Change {
    pub field: ChangeField,
    pub from: String,
    pub to: String,
    pub line: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChangeField { Duration, Date, Price, Service }

#[derive(Clone, Debug)]
pub struct Kaj {
    pub field: String,
    pub val: String,
    pub line: String,
}

pub struct DayInfo {
    pub title: &'static str,
    pub tip: &'static str,
    pub extra: u32,
    pub only_typo: bool,
    pub only_change: bool,
    pub only_kaj: bool,
    pub only_math: bool,
    pub hard: bool,
    pub bonus_x: u32,
}

pub const DAYS: [DayInfo; 10] = [
    DayInfo { title: "Første arbejdsdag", tip: "Velkommen! Læs kundens seddel og skriv det hele ind i kontrakten. Hold øje med uret: vi møder kl. 8 og har fri kl. 16!", extra: 0, only_typo: false, only_change: false, only_kaj: false, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Stavefejl-tirsdag", tip: "Pas på! Nogle kunder har fået lillebror til at skrive sedlen. Læs, hvordan de SELV staver deres navn.", extra: 0, only_typo: true, only_change: false, only_kaj: false, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Skifte-mening-onsdag", tip: "I dag skifter kunderne mening midt i det hele. Vent til kunden er færdig med at snakke, før du sender!", extra: 0, only_typo: false, only_change: true, only_kaj: false, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Kollega-Kaj-torsdag", tip: "Kollega Kaj vil så gerne hjælpe. Men Kaj hører ikke så godt. Stol på kunden — ikke på Kaj.", extra: 0, only_typo: false, only_change: false, only_kaj: true, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Fredags-kaos", tip: "Fredag! Stavefejl, skift af mening OG Kaj. Alt på én gang. Jeg har taget mine lykkesokker på.", extra: 0, only_typo: false, only_change: false, only_kaj: false, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Regne-mandag", tip: "Nyt i dag: nogle kunder siger, hvad de betaler PR. UGE. Så skal du selv regne prisen ud: 50 kr om ugen i 3 uger = 150 kr!", extra: 0, only_typo: false, only_change: false, only_kaj: false, only_math: true, hard: false, bonus_x: 1 },
    DayInfo { title: "Fart-på-dag", tip: "Nu går det stærkt! Der kommer en ekstra kunde i dag. Jeg har smurt stemplet.", extra: 1, only_typo: false, only_change: false, only_kaj: false, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Kaj har fri", tip: "Kaj har fri! Til gengæld har ALLE kunder både stavefejl OG skifter mening.", extra: 0, only_typo: true, only_change: true, only_kaj: false, only_math: false, hard: false, bonus_x: 1 },
    DayInfo { title: "Dobbelt-bonus-dag", tip: "Dobbelt bonus! Bliver du færdig før fyraften, får du DOBBELT bonus.", extra: 0, only_typo: false, only_change: false, only_kaj: false, only_math: false, hard: false, bonus_x: 2 },
    DayInfo { title: "Superkaos", tip: "Sidste dag! Alle tricks er i spil — flere på én gang. Klarer du den, har du gennemført spillet!", extra: 0, only_typo: false, only_change: false, only_kaj: false, only_math: false, hard: true, bonus_x: 1 },
];

pub struct Rng(f64);

impl Rng {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as f64;
        Rng(seed.rem_euclid(1000000.0))
    }
    pub fn next(&mut self) -> f64 {
        self.0 = (self.0 * 1103515245.0 + 12345.0).rem_euclid(9.223372036854775807e18);
        self.0 / 9.223372036854775807e18
    }
    pub fn range(&mut self, a: usize, b: usize) -> usize {
        if b <= a { return a; }
        a + ((self.next() * (b - a) as f64) as usize) % (b - a)
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.range(0, v.len())] }
    pub fn chance(&mut self, p: f64) -> bool { self.next() < p }
}

fn other_than<'a, T: PartialEq + Copy>(list: &'a [T], v: T, rnd: &mut Rng) -> T {
    let filtered: Vec<T> = list.iter().copied().filter(|x| *x != v).collect();
    *rnd.pick(&filtered)
}

pub fn misspell(name: &str, rnd: &mut Rng) -> String {
    let mut out: Vec<char> = name.chars().collect();
    if out.len() < 4 { return name.to_string(); }
    match rnd.range(0, 6) {
        0 => { // duplicate a letter inside a word
            let i = rnd.range(2, out.len());
            let c = out[i - 1];
            out.insert(i, c);
        }
        1 => { // swap two letters
            let i = rnd.range(1, out.len() - 1);
            out.swap(i, i + 1);
        }
        2 => { // drop a letter (not the first)
            let i = rnd.range(1, out.len());
            out.remove(i);
        }
        3 => { // change i -> y
            let i = rnd.range(1, out.len());
            if out[i] == 'i' || out[i] == 'I' { out[i] = 'y'; }
        }
        4 => { // change e -> æ
            let i = rnd.range(1, out.len());
            if out[i] == 'e' || out[i] == 'E' { out[i] = 'æ'; }
        }
        _ => { // double a vowel
            let i = rnd.range(1, out.len());
            let c = out[i];
            out.insert(i + 1, c);
        }
    }
    out.into_iter().collect()
}

pub fn spell_diff(navn: &str, typo: &str) -> String {
    let a: Vec<&str> = navn.split_whitespace().collect();
    let b: Vec<&str> = typo.split_whitespace().collect();
    let mut w = a.last().copied().unwrap_or("");
    for (i, x) in a.iter().enumerate() {
        if b.get(i).copied().unwrap_or("") != *x { w = x; break; }
    }
    w.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("-").to_uppercase()
}

fn load_hello(svc: Service, rnd: &mut Rng) -> String {
    let idx = match svc {
        Service::Hundeluftning => 0, Service::Kagebagning => 1, Service::Cykelreparation => 2,
        Service::Havearbejde => 3, Service::Lektiehjælp => 4, Service::Ansigtsmaling => 5,
    };
    (*rnd.pick(HELLO[idx])).to_string()
}

fn load_closer(rnd: &mut Rng) -> String { (*rnd.pick(&CLOSERS)).to_string() }

fn choose_change_field(math: bool, rnd: &mut Rng) -> ChangeField {
    let options: &[ChangeField] = if math {
        &[ChangeField::Duration, ChangeField::Date, ChangeField::Service]
    } else {
        &[ChangeField::Duration, ChangeField::Date, ChangeField::Price, ChangeField::Service]
    };
    *rnd.pick(options)
}

fn val_text(field: ChangeField, v: &str) -> String {
    match field { ChangeField::Price => format!("{} kr", v), _ => v.to_string() }
}

fn caption(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(ch) => ch.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn build_day(day: u32, recent: &Vec<String>, rnd: &mut Rng) -> Vec<Customer> {
    let info = &DAYS[(day - 1).min(MAX_DAY as u32 - 1) as usize];
    let n = (if day <= 4 { 3 } else if day == 5 { 4 } else { 4 + (day - 5) / 2 }).min(6) + info.extra;
    let mut used = recent.clone();
    let mut last_service: Option<Service> = None;
    let mut list = Vec::new();

    for _i in 0..n {
        let mut name = String::new();
        let mut guard = 0;
        loop {
            name = make_name(rnd);
            guard += 1;
            if guard > 60 { break; }
            let first = name.split_whitespace().next().unwrap_or("");
            if !used.contains(&name) && !used.contains(&first.to_string()) { break; }
        }
        let first = name.split_whitespace().next().unwrap_or("").to_string();
        used.push(name.clone());
        used.push(first);

        let service = match last_service {
            Some(s) => other_than(&Service::ALL, s, rnd),
            None => *rnd.pick(&Service::ALL),
        };
        last_service = Some(service);

        let body = [(0.94, 0.36, 0.58), (0.20, 0.72, 0.71), (1.0, 0.85, 0.30), (1.0, 0.76, 0.85), (0.66, 0.91, 0.89), (0.50, 0.84, 0.66)][rnd.range(0, 6)];
        let shape = rnd.range(0, 5) as u8;
        let acc = rnd.range(0, 4) as u8;

        // trick flags
        let mut typo = false;
        let mut change = false;
        let mut kaj = false;
        let mut math = false;
        if day == 1 { /* none */ }
        else if day == 2 { typo = true; }
        else if day == 3 { change = true; }
        else if day == 4 { kaj = true; }
        else if day == 5 {
            let r = rnd.range(0, 4);
            typo = r < 2;
            change = r == 1;
            kaj = r >= 1 && rnd.chance(0.6);
        } else if day == 6 { math = true; }
        else if info.only_typo && info.only_change { typo = true; change = true; }
        else if info.only_typo { typo = true; }
        else if info.only_change { change = true; }
        else if info.only_kaj { kaj = true; }
        else if info.only_math { math = true; }
        else if info.hard { typo = true; change = true; kaj = true; math = true; }
        else {
            if rnd.chance(0.55) { math = true; }
            if rnd.chance(0.45) { typo = true; }
            if rnd.chance(0.5) { kaj = true; }
            if rnd.chance(0.55) { change = true; }
        }
        if info.only_math { typo = false; change = false; kaj = false; }
        if info.only_kaj { typo = false; change = false; math = false; }
        if info.only_change { typo = false; math = false; kaj = false; }
        if info.only_typo { change = false; math = false; kaj = false; }

        let mut duration: String = (*rnd.pick(&DURATIONS)).to_string();
        let date: String = (*rnd.pick(&DATES)).to_string();
        let mut price = PRICES[rnd.range(0, PRICES.len())];
        let mut math_rate = None;
        let mut math_line = None;

        if math {
            duration = (*rnd.pick(&WEEK_DURATIONS)).to_string();
            let w = weeks_of(&duration);
            let rates: Vec<i32> = [50, 100, 150].into_iter().filter(|&r| r * w as i32 <= 300).collect();
            let rate = *rnd.pick(&rates);
            math_rate = Some(rate);
            price = rate * w as i32;
            math_line = Some(load_math_line(rate, rnd));
        }

        let note_name = if typo { misspell(&name, rnd) } else { name.clone() };
        let typo_line = if typo {
            let spell = spell_diff(&name, &note_name);
            Some(load_typo_line(&name, &spell, rnd))
        } else { None };

        let mut correct = Correct {
            name: name.clone(),
            service,
            duration: duration.clone(),
            date: date.clone(),
            price,
        };

        let change_info: Option<Change> = if change {
            let field = choose_change_field(math, rnd);
            let (from, to): (String, String) = match field {
                ChangeField::Duration => {
                    let list: Vec<&str> = if math {
                        let rate = math_rate.unwrap_or(150);
                        WEEK_DURATIONS.to_vec().into_iter().filter(|d| rate * weeks_of(d) as i32 <= 300).collect()
                    } else {
                        DURATIONS.to_vec()
                    };
                    let to = other_than(&list, duration.as_str(), rnd).to_string();
                    (duration.clone(), to)
                }
                ChangeField::Date => (date.clone(), other_than(&DATES, date.as_str(), rnd).to_string()),
                ChangeField::Price => (price.to_string(), other_than(&PRICES, price, rnd).to_string()),
                ChangeField::Service => (service.name().to_string(), other_than(&Service::ALL, service, rnd).name().to_string()),
            };
            // apply the change
            match field {
                ChangeField::Duration => {
                    correct.duration = to.clone();
                    if math {
                        let rate = math_rate.unwrap_or(50);
                        correct.price = rate * weeks_of(&to) as i32;
                    }
                }
                ChangeField::Date => correct.date = to.clone(),
                ChangeField::Price => correct.price = to.parse().unwrap_or(price),
                ChangeField::Service => {
                    correct.service = Service::ALL.iter().copied().find(|s| s.name() == to.as_str()).unwrap_or(service);
                }
            }
            let line = load_change_line(field, &to, rnd);
            Some(Change { field, from, to, line })
        } else { None };

        // display values stay as printed on the note; correct holds post-change values
        let kaj_info: Option<Kaj> = if kaj {
            let mut field_choice: Vec<&str> = vec!["price", "date", "duration"];
            if let Some(c) = &change_info {
                field_choice.retain(|&f| match c.field {
                    ChangeField::Price => f != "price",
                    ChangeField::Date => f != "date",
                    ChangeField::Duration => f != "duration",
                    ChangeField::Service => true,
                });
            }
            if !field_choice.is_empty() {
                let field_s = field_choice[rnd.range(0, field_choice.len())];
                let (val, line) = match field_s {
                    "price" => {
                        let v = other_than(&PRICES, correct.price, rnd).to_string();
                        (v.clone(), load_kaj_line(&format!("{} kr", v), rnd))
                    }
                    "date" => {
                        let v = other_than(&DATES, correct.date.as_str(), rnd).to_string();
                        (v.clone(), load_kaj_line(&v, rnd))
                    }
                    _ => {
                        let list: Vec<&str> = if math { WEEK_DURATIONS.to_vec() } else { DURATIONS.to_vec() };
                        let v = other_than(&list, correct.duration.as_str(), rnd).to_string();
                        (v.clone(), load_kaj_line(&v, rnd))
                    }
                };
                Some(Kaj { field: field_s.to_string(), val, line })
            } else { None }
        } else { None };

        list.push(Customer {
            name: name.clone(),
            note_name,
            shape, body, acc, service,
            duration,
            date,
            price,
            math_rate,
            hello: load_hello(service, rnd),
            closer: load_closer(rnd),
            typo_line,
            math_line,
            change: change_info,
            kaj: kaj_info,
            correct,
        });

        // avoid duplicating names within the day
        // (used list already tracks)
    }
    list
}

fn make_name(rnd: &mut Rng) -> String {
    format!("{} {}", rnd.pick(&FIRST), rnd.pick(&LAST))
}

fn load_math_line(rate: i32, rnd: &mut Rng) -> String {
    let line = *rnd.pick(&MATH_LINES);
    line.replace("{r}", &format!("{} kr", rate))
}

fn load_typo_line(navn: &str, spell: &str, rnd: &mut Rng) -> String {
    let line = *rnd.pick(&TYPO_LINES);
    line.replace("{navn}", navn).replace("{spell}", spell)
}

fn load_change_line(field: ChangeField, to: &str, rnd: &mut Rng) -> String {
    let line = *rnd.pick(&CHANGE_LINES);
    let desc = caption(&val_text(field, to));
    line.replace("{v}", &desc.to_lowercase()).replace("{V}", &desc.to_uppercase())
}

fn load_kaj_line(val: &str, rnd: &mut Rng) -> String {
    let line = *rnd.pick(&KAJ_LINES);
    line.replace("{v}", val)
}

pub fn norm(s: &str) -> String {
    let mut out = s.trim().to_lowercase();
    while out.contains("  ") { out = out.replace("  ", " "); }
    out
}

pub fn format_kr(n: i32) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    out.chars().rev().collect::<String>() + " kr"
}
