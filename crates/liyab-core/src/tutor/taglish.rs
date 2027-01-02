//! Round 20: questions in Taglish, the mix of Tagalog and English in which students in the
//! Philippines write to each other, and so to Lia. Round 21: and in Bisaya, as students in Mindanao
//! and the Visayas do, from Butuan to Cebu.
//!
//! "paano i-connect yung servo sa board" asks what "how do I connect the servo to the board" asks.
//! Her notes are English, and so are the words of the subject: servo, pin, blink, error. What is
//! Tagalog is what holds the sentence together, and a few verbs. So those are read as their English
//! words before anything else looks at the question. It is no translator: what it makes of a
//! sentence is not good English, and nobody sees it. A word it does not know is left out, for in
//! such a sentence it is one more word of Tagalog and says nothing to a note.
//!
//! The words come from 991 questions a language model wrote the way a Filipino student texts, the
//! most frequent first, and from what belongs beside them; those of Bisaya from 1,344 more, each with
//! its meaning in English beside it.

use super::{is_english, model, stem, Model};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// What stands for each word: the English, a colon, and the words of Tagalog it is read for. Behind
/// the colon alone are words that only hold a sentence together or address somebody.
const WORDS: &str = "\
how: paano pano papaano panu paanong
why: bakit bkit bkt bakt bat ba't
what: ano anong anu anung
when: kailan kelan kapag pag tuwing
while: habang
where: saan san nasaan asan saang saan-saan
which: alin aling
who: sino kanino
how many: ilan ilang
how much: gaano magkano
if: kung
not: hindi di 'di
does not: ayaw
no: wala walang
do not: huwag wag bawal
can: pwede pede pde puwede pwedeng pedeng puwedeng maaari maaaring maari kaya kayang
need: kailangan kelangan kailangang kelangang
should: dapat
want: gusto gustong nais balak
use: gamit gamitin gagamitin gumamit gumagamit ginagamit ginamit gagamit paggamit magagamit nagagamit magamit
work: gumana gumagana gagana gana nagana gumanang paganahin pagana mapapagana pagaganahin umaandar umandar tumatakbo tumakbo tatakbo takbo mapaandar mapapaandar magpatakbo patakbuhin
make: gawin gawan pakigawa pakigawan gagawin gumawa gumagawa ginagawa ginawa gawa gawing gagawing gagawa paggawa magawa magagawa makagawa makakagawa ginagawang
know: malaman malalaman alam alamin nalaman
get: makuha makukuha kunin kumuha kukunin nakukuha nakuha pagkuha kumukuha
see: makita nakikita makikita nakita tingnan tignan titingnan
shows: patingin lumalabas lumabas lalabas ipakita ipapakita pakita pinapakita nagpapakita
happens: mangyayari nangyayari nangyari mangyari
read: basahin babasahin mabasa mababasa basa binabasa pagbasa nababasa magbasa bumasa makabasa binasa
write: isulat isusulat sulat pagsulat sulatan sumulat
put: ilagay ilalagay maglagay lagay nilagay paglagay lagyan nilagyan isaksak nakasaksak saksak pagkasaksak
connect: ikonekta ikokonekta ikonek ikokonek konekta konek kumonekta ikabit ikakabit kabit nakakabit magkabit magkakabit nakakonekta kumokonekta makakonekta
change: palitan papalitan baguhin babaguhin magbago nagbabago magpalit nababago nagbago binago pagbabago
turn off: patayin mamatay namamatay pinapatay nakapatay pinatay namatay patay pakipatay
turn on: buksan bubuksan sindihan umilaw umiilaw iilaw nakabukas bukas mabuksan pailawin mapailaw pagbukas binuksan sindi sumindi isindi pasindihan pakisindi pakibukas paandarin magbukas nagbubukas ibukas
open: bumukas bumubukas bubukas nabuksan
close: isara isasara sarado nakasara sumara nagsara magsara pakisara
dark: madilim dilim dumilim dumidilim kadilim
bright: maliwanag liwanag lumiwanag
near: malapit lapit lumapit lumalapit malapitan
touch: hinawakan nahawakan mahawakan hinipo
hear: marinig narinig naririnig nakarinig
passes: dumaan dumadaan dadaan napadaan
there is: may mayroon mayroong merong
dry: tuyo natuyo tuyot nanunuyo
heat: init
smoke: usok
fire: apoy
light: ilaw ilaw-ilaw
press: pindutin pinindot pinipindot pindot pipindutin napindot nakapindot pagpindot pumindot
turn: paikutin paikot-ikot paikot-ikutin umikot umiikot ikot iikot pag-ikot paikot ikutin
move: gumalaw galaw gumagalaw galawin mapagalaw ginagalaw
send: magpadala ipadala ipapadala magpapadala padala nagpapadala
receive: tumanggap matanggap natatanggap tumatanggap natanggap makatanggap
stop: ihinto itigil tumigil tumitigil huminto humihinto hihinto patigilin tigil hinto titigil
start: simulan magsimula umpisa umpisahan simula magsisimula nagsisimula nag-uumpisa magsisimulang mag-umpisa
fix: ayusin maayos aayusin inaayos mag-ayos naayos pag-ayos
understand: maintindihan naiintindihan intindihin gets maunawaan
confused: nalilito naguguluhan magulo gulo nakakalito
count: bilangin magbilang bilang binibilang nagbibilang pagbilang
measure: sukatin sukat sinusukat pagsukat masukat
wait: hintayin maghintay antayin naghihintay hintay antay
again: ulit ulitin paulit-ulit umuulit nauulit inuulit uulitin
save: itago itabi i-save itatago
buy: bumili bilhin bibilhin nabili bibili bili
choose: piliin pipiliin pumili pagpili pinili mapili
erase: burahin mabura nabura mabubura binubura buburahin
lost: nawala nawawala mawala nawalan mawawala
burn: masunog nasunog masusunog sunog sumabog umuusok
broken: sira masira nasira nasisira masisira
add: idagdag magdagdag dagdagan madagdag dagdag
less: bawasan bawas nakakabawas kulang konti kaunti
separate: hiwalay ihiwalay hiwalayin paghiwalayin
at the same time: sabay sabay-sabay pagsabayin magkasabay pinagsabay
combine: pagsamahin pagsasamahin pinagsama isama kasama
control: kontrolin makontrol ma-control kontrol mako-control
convert: magconvert
copy: kopyahin
call: tawagin tatawagin tumawag tawag tinatawag tinawag
say: sinasabi sabi sabihin nagsasabi sinabi
error: nagkakamali nagkamali nagrereklamo reklamo
wrong: mali maling
right: tama tamang wasto
difference: pinagkaiba pagkakaiba pinagkakaiba kaibahan pagkaiba
other: iba ibang magkaiba kaiba magkaibang
same: pareho parehong magkapareho parehas katumbas tugma
example: halimbawa
name: pangalan pangalanan
slower: pabagalin bagalan bagalin pabagal
faster: pabilisin bilisan bilisin pabilis
shakes: nanginginig nangangatal nangangatog
slow: mabagal bagal
fast: mabilis bilis kabilis mabilisan
noise: maingay ingay
hot: mainit uminit umiinit nag-iinit
cold: malamig lamig
strong: malakas lakas
weak: mahina hina
big: malaki laki malaking kalaki lumaki
largest: pinakamalaki
smallest: pinakamaliit
sum: pakisuma isuma sumahin
order: pagkakasunod pagkakasunud pagkakasunodsunod
small: maliit liit
long: mahaba haba kahaba mahabang
short: maikli iksi maikling
high: mataas taas mataas-taas
low: mababa baba
hard: mahirap hirap
easy: madali madaling
many: marami maraming madami madaming dami karami
all: lahat
one: isa isang iisa iisang mag-isa
two: dalawa dalawang
three: tatlo tatlong
four: apat
five: lima limang
six: anim
seven: pito pitong
eight: walo walong
nine: siyam
ten: sampu sampung
list: listahan lista
first: una unang
last: huli huling
second one: pangalawa pangalawang ikalawa
inside: loob
outside: labas
middle: gitna
beside: tabi katabi
after: pagkatapos pagkalipas makalipas matapos
then: tapos
before: bago
because: dahil kasi
but: pero ngunit
and: at tsaka saka
more: mas
good: maganda magandang mabuti mabuting
goes: napupunta pumupunta pupunta
reach: abot umabot
be: maging magiging naging
or: o
to: para papunta patungo hanggang
from: mula galing
than: kaysa kesa
always: laging lagi palagi palaging
sometimes: minsan
suddenly: bigla biglang
only: puro lang lamang
instead: imbes
times: beses
time: oras
clock: orasan relo
alarm: alarma
message: mensahe
phone: cellphone selpon
how long: tagal katagal matagal
far: layo kalayo malayo distansya
weight: timbang bigat
sound: tunog tumunog tumutunog patunugin patugtugin
voltage: boltahe
current: amperahe
light bulb: bombilya
wire: kable
wall: saksakan
value: halaga
problem: problema
reason: dahilan
meaning: ibig kahulugan
help: tulong patulong tulungan nakakatulong
teach: turo ituro turuan paturo
learn: matuto mag-aral pag-aralan
full: puno mapuno napuno
too much: sobra sobrang masyado masyadong
important: importante mahalaga
free: libre
safe: ligtas
dangerous: delikado
new: bago-bago bagong
old: luma
page: pahina
garbage: basura
way: paraan paraang
directly: diretso direkta direktang diretsong
pass: ipasa ipapasa pagpasa
ask: tanong magtanong nagtatanong tanungin
answer: sagot sagutin masagot
every: kada bawat
under: ilalim
above: ibabaw
back: likod bumalik bumabalik pabalik ibalik
return: isauli
limit: limitasyon
exceed: lumagpas lumampas lampas
run out: maubos nauubos naubos naubusan nauubusan
command: utos utusan
content: laman
look: itsura hitsura
color: kulay
red: pula pulang
green: berde berdeng
blue: asul bughaw
white: puti puting
black: itim
water: tubig diligan dinidiligan magdilig dinilig pagdidilig
soil: lupa
air: hangin
rain: ulan
plant: halaman
door: pinto pintuan
window: bintana
room: kwarto silid
house: bahay
temperature: temperatura
fan: bentilador elektrikpan
pump: bomba
battery: baterya
electricity: kuryente
night: gabi
day: araw
second: segundo
minute: minuto
road: kalsada
car: kotse sasakyan
person: tao taong
animal: hayop
hand: kamay
front: harap harapan
around: paligid
play: patugtog tugtog
hold: hawak hawakan
flow: daloy dumadaloy
enough: sapat
distance: agwat
: paki pakiusap bang niyo nyo sige mag nag naka pinaka maka ma yung 'yung ung 'ung ang ng nang sa na ba po opo ay si sina mga naman namang nga pala daw raw din rin pa muna sana talaga ho eh ko mo ako akong ka kang ikaw siya niya nya sya kami tayo namin natin nila sila kanila kanya aking akin iyo inyo ito itong nitong nito eto 'to tong yan 'yan yang yun 'yun yon yong iyon iyan yaon nyan niyan nun niyon noon nung noong dito diyan dyan doon dun roon rito meron nasa parang para-para kahit kahit-ano sarili ganun ganito ganoon ganyan ganitong halip kay kina kong mong dapat-ba mismo mismong talagang agad siguro baka
: boss sir maam ma'am mam idol paps lods lodi kuya ate bro pre tol master-po guys pogi newbie";

/// The same for Bisaya. What is not in here is looked up among the words of Tagalog: the two share many,
/// and give some another meaning, such as `palit`, to buy here and to change there.
const BISAYA: &str = "\
how: unsaon unsaun unsaonon giunsa gi-unsa ginaunsa giunsang unsaa
what: unsa unsay unsang unsas nsa usa'y
why: ngano nganong nganu nganung ngnong ngano'ng nano nanong naunsa nauunsa
when: kanus-a kanusa inig kanus-ang
where: asa asang hain diin aha
who: kinsa kinsay
how many: pila pilay tagpila
if: kung kon og-kon kng
not: dili dli di dile wa
no: wala walay wla wlay waay
do not: ayaw ayaw'g bawal
can: pwede puyde puwede pwde pwd puydi mahimo mahimong pde
need: kinahanglan kinahanglana kinahanglanon kailangan kilangan kinahanglang
should: dapat dpat angay
want: gusto ganahan gustong
use: gamit gamiton gamita mogamit mugamit gigamit paggamit naggamit gamitan magamit nagamit gina-gamit pagamit
work: gana mugana mogana migana nigana mugna nagana gagana andar moandar muandar niandar miandar nag-andar paandaron paandara umandar
run: dagan modagan mudagan nagdagan padagan padaganon padagana mapadagan
do: buhat buhaton buhata mobuhat mubuhat gibuhat magbuhat pagbuhat
make: himo himoon himuon himoa mohimo muhimo gihimo maghimo paghimo mahimo'g
get: kuha kuhaon kuhaa makuha mokuha mukuha pagkuha nakuha
see: makita makit-an makitan makit-e nakita kita tan-aw tan-awon tan-awa motan-aw makakita makit-ang
find: pangita pangitaon pangitaa mangita makapangita
shows: mugawas mogawas migawas nigawas gipakita ipakita pakita nagpakita mopakita mupakita makapakita
happens: mahitabo nahitabo mahinabo nahinabo nangyari
read: basa basahon basaha mabasa mobasa mubasa pagbasa mabasahan
write: sulat isulat sulatan sulata magsulat mosulat pagsulat
put: butang ibutang butangan butangi gibutang magbutang pagbutang isaksak i-saksak saksak
connect: sumpay isumpay sumpayon nakasumpay magsumpay pagsumpay ikonek ikonekta ikonekt konekta konek
remove: tangtang tangtangon tangtanga kuhaan natangtang pagtangtang
change: ilis ilisan ilisi mailisan pag-ilis usba usbon usbi mausab giusab pag-usab bag-ohon musaka-usab
turn off: palong palonga palongon mapalong mopalong mupalong napalong mapawong pawong pawnga
light: suga siga mosiga musiga misiga nisiga masiga pasigaon pasigaa
light bulb: bombilya
press: pislit pislita pisliton napislit pagpislit pindot pindota pindoton napindot hikapon
turn: tuyok motuyok mutuyok nagtuyok patuyokon pagtuyok
move: lihok molihok mulihok milihok nilihok naglihok palihokon
send: padala ipadala mopadala mupadala magpadala napadala
receive: dawat madawat modawat mudawat nadawat makadawat
stop: hunong mohunong muhunong mihunong nihunong pahunong pahunongon hunongon undang moundang
start: sugod sugdan sugdi mosugod musugod magsugod misugod pagsugod
fix: ayo ayohon ayuhon ayoha maayo-pag paayo pag-ayo naayo
understand: sabot masabtan makasabot nakasabot kasabot makasabut
confused: libog naglibog nalibog kalibog
count: ihap ihapon moihap muihap mag-ihap ihapa
measure: sukod sukdon masukod mosukod sukda pagsukod
wait: hulat hulaton maghulat mohulat naghulat
again: usab utro utroha balik balikon balika makaduha pagbalik
save: tipig tipigan tipigi magtipig
buy: palit paliton mopalit mupalit makapalit napalit
choose: pili pilion pilia mopili gi-pili napili pagpili makapili
erase: papas papason papasa mapapas
lost: nawala mawala nahanaw
burn: sunog masunog nasunog mobuto nibuto aso nag-aso
broken: guba naguba maguba daot daut madaot nadaot naguba-ba
add: dugang dugangan dugangi idugang magdugang
less: kulang kuwang gamay-ra
at the same time: dungan magdungan pagdungan madungan sabay mag-dungan
control: kontrol kontrola kontrolon kontrolahon controlon
call: tawag tawagon tawaga motawag
say: ingon niingon miingon nag-ingon giingon sulti sultihi
wrong: sayop masayop nasayop sala mali maling lahi
right: sakto saktong insakto tama husto
difference: kalainan kalahian kaibahan kalahi-an gikalainan
other: lain laing uban ubang pikas
same: parehas parehos pareha susama
example: pananglitan ehemplo
name: ngalan
slow: hinay hinay-hinay mahinay makapahinay nahinay
fast: paspas paspasan paspasa kapaspas kadagan
strong: kusog kusgan lig-on
weak: huyang luya
noise: saba nagsaba
sound: tingog motingog mutingog tunog mo-tingog
hot: init moinit muinit mainit nag-init nainit gainit nainitan
cold: bugnaw tugnaw
big: dako dakong dagko daku
small: gamay gagmay gamayng
long: dugay kadugay taas-kaayo malungtad molungtad
high: taas musaka mosaka
low: ubos ubosan mobaba
hard: lisod lisud
easy: sayon dali daling dalion
many: daghan daghang kadaghan gidaghanon
all: tanan tanang
one: usa isa
two: duha duhang
three: tulo tulong
four: upat
first: una unang mauna una-una
last: katapusan ulahi
inside: sulod
outside: gawas
beside: tapad kilid
after: human pagkahuman mahuman nahuman
before: ayha
because: tungod tungud
but: pero apan
and: og ug
goes: moadto muadto miadto
from: gikan
always: permi pirmi kanunay sige cge sigi
sometimes: usahay panagsa
suddenly: kalit
only: ra puro lamang lang
instead: imbes
time: oras higayon
then: unya dayon
now: karon ron
sleep: tulog matulog patulogon
problem: problema
reason: rason hinungdan
meaning: pasabot ipasabot kahulogan kahulugan ipasabut
explain: saysay isaysay
help: tabang tabangi tabangan patabang motabang makatabang tabange
teach: tudlo tudloi tudluan itudlo tudlui
learn: tuon magtuon makat-on kat-on
know: kabalo kahibalo nakabalo makabalo kblo kibaw mahibaloan mahibal-an pagkabalo pagkahibalo kahibaw makahibalo
full: puno mapuno napuno
too much: sobra sobrahan kapin
safe: luwas
dangerous: delikado
new: bag-o bag-ong
old: daan karaan
way: paagi
directly: diretso diretsong direkta
ask: mangutana pangutana mag-ask pangutan-on
answer: tubag tubaga motubag
every: kada matag
under: ilalom
above: ibabaw
command: sugo
list: listahan lista
color: kolor
red: pula pulang
green: berde lunhaw
blue: asul
white: puti puting
black: itom
water: tubig
flood: baha
soil: yuta
air: hangin
rain: ulan uwan
plant: tanom
door: pultahan
window: bintana
room: kwarto
house: balay
battery: baterya
electricity: kuryente koryente
wire: alambre
night: gabii
day: adlaw
month: bulan
second: segundo
minute: minuto
person: tawo tao
hand: kamot
part: bahin
enough: igo igong
open: abli abrihan ablihan ablihi
close: sirado sirad-i isira sirhan
number: numero
code: kodigo
empty: blanko blangko
bright: hayag kahayag
dark: ngitngit
price: presyo bili
cheap: barato
expensive: mahal
save power: tipid makadaginot daginot
or: o
to: ngadto padulong hangtod
even: bisan maski maskin bisag
maybe: basin tingali basig
or not: ba-kaha
while: samtang
good: maayo maayong nindot
more: mas
: pag mag nag gi ma maka naka daw buot po akon kabuok silang
: sa ang nga ni kini kining kani kaning aning ani ana anang kana kanang ning niini nga'g sini tong diri dinhi didto dihay dapit dapita ka ko koy kog ako akong akoa akoang nako nakong nko nato namo namong akng imo imong nimo nimong ikaw siya siyay cya siyag mi mo sila iyang iya kay man ba ra-man raman ra-ba rapud pud sad pod jud gyud gyod gud juy diay bitaw unta kaha beh bi bay bai kaayo na pa pay naa naay nay naang duna dunay may mga si para sa-akong noh oy uy pls lagi nang ron-pa og-unsa gihapon";

/// Words of Bisaya that are nothing else: one of them says that the sentence is.
const TELLING_BISAYA: &[&str] = &[
    "unsaon", "unsaun", "giunsa", "gi-unsa", "unsa", "unsay", "unsang", "ngano", "nganong", "nganu", "ngnong", "dili", "dli",
    "kanus-a", "kanusa", "kinsa", "kinsay", "naay", "walay", "wlay", "nako", "nimo", "akoang", "gamiton", "buhaton", "buhata",
    "mugana", "mogana", "nigana", "kinahanglan", "kinahanglang", "kaayo", "gihapon", "gyud", "jud", "makit-an", "tabangi",
    "patabang", "ilisan", "usbon", "musiga", "mosiga", "bisan", "aning", "kining", "ibutang", "asa", "duha", "dungan",
    "magdungan", "daghan", "karon", "tungod", "gikan", "pag-ayo", "palongon", "mapalong",
];

/// Words of Tagalog that are neither English nor anything of a program: one of them is enough to
/// say what kind of sentence it is.
const TELLING: &[&str] = &[
    "paki", "pakisindi", "pakipatay", "pakibukas", "yong", "gawin", "gawan", "ipakita", "buksan", "patayin", "sindihan", "paano", "pano", "papaano", "panu", "bakit", "bkit", "ano", "anong", "yung", "'yung", "ung", "ang", "hindi", "ayaw",
    "kailangan", "kelangan", "kailangang", "kung", "mga", "pwede", "pede", "puwede", "pwedeng", "walang", "kapag",
    "kasi", "naman", "dapat", "gusto", "itong", "saan", "kailan", "kelan", "ilang", "gaano", "gumana", "gumagana",
    "gamitin", "gagamitin", "ginagamit", "pinagkaiba", "nang", "ng", "meron", "alin", "aling",
];

/// The words of [`TELLING`] that Bisaya has as well.
const SHARED: &[&str] = &["ang", "mga", "pwede", "pede", "puwede", "kung", "dapat", "gusto", "kailangan"];

/// Short words of Tagalog that may be something else when they stand alone, such as the `lang` of a
/// lang item. Two of them say what kind of sentence it is.
const TOGETHER: &[&str] = &[
    "ba", "sa", "ko", "po", "lang", "na", "pa", "rin", "din", "mo", "yan", "ito", "kaya", "ay", "si", "di", "ayos", "tama",
];

/// What is put before a word to make a verb of it: "mag-connect", "i-debug", "nag-error".
const BEFORE: &[&str] = &[
    "paki", "makapag", "nakapag", "nakaka", "pinaka", "pagka", "magpa", "nagpa", "magka", "nagka", "maka", "naka", "mapa", "ipag",
    "pang", "mag", "nag", "pag", "ipa", "ma", "na", "pa", "in", "i",
];

/// What is put before a word in Bisaya, besides: "mo-run", "gi-press", "mu-blink", "ni-stop".
const BEFORE_IN_BISAYA: &[&str] = &["gipa", "gina", "paki", "naga", "mo", "mu", "gi", "ni", "mi", "ka", "e"];

/// Which of the two a question is written in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tongue {
    Tagalog,
    Bisaya,
}

type Words = HashMap<&'static str, &'static str>;

fn words_of_a_table(table: &'static str) -> Words {
    let mut words = HashMap::new();
    for line in table.lines() {
        let (english, others) = line.split_once(':').expect("a colon behind the English");
        for word in others.split_whitespace() {
            words.entry(word).or_insert(english.trim());
        }
    }
    words
}

/// The English a word stands for in a sentence of that tongue. Empty for one that says nothing to a note.
fn stands_for(tongue: Tongue, word: &str) -> Option<&'static str> {
    static TAGALOG: OnceLock<Words> = OnceLock::new();
    static IN_BISAYA: OnceLock<Words> = OnceLock::new();
    let tagalog = || TAGALOG.get_or_init(|| words_of_a_table(WORDS)).get(word);
    let bisaya = || IN_BISAYA.get_or_init(|| words_of_a_table(BISAYA)).get(word);
    match tongue {
        Tongue::Tagalog => tagalog(),
        Tongue::Bisaya => bisaya().or_else(tagalog),
    }
    .copied()
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '\'' | '-' | '_')
}

/// The pieces of a text, each a word or what stands between two.
fn pieces(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let kind = is_of_a_word(first);
        let end = rest.find(|letter| is_of_a_word(letter) != kind).unwrap_or(rest.len());
        found.push(&rest[..end]);
        rest = &rest[end..];
    }
    found
}

/// Whether a question is written in Taglish or in Bisaya: it has a word that is nothing else, or two of
/// those that may be Tagalog. The one with more of its own words has it, and Tagalog when they are even.
fn tongue_of(question: &str) -> Option<Tongue> {
    let words: Vec<String> = pieces(question).iter().map(|piece| piece.to_ascii_lowercase()).collect();
    let many = |these: &[&str]| words.iter().filter(|word| these.contains(&word.as_str())).count();
    let has = |word: &&&str| words.iter().any(|other| other == **word);
    let (tagalog, bisaya) = (many(TELLING), many(TELLING_BISAYA));
    // `ang` and `mga` stand in both, and say nothing of which it is.
    if bisaya > tagalog - many(SHARED) {
        Some(Tongue::Bisaya)
    } else if tagalog > 0 || TOGETHER.iter().filter(has).count() >= 2 {
        Some(Tongue::Tagalog)
    } else {
        None
    }
}

/// Whether a question is written in one of the two.
pub(super) fn is_taglish(question: &str) -> bool {
    tongue_of(question).is_some()
}

/// Whether a word is one she or the encoder knows. `pull-up` is when both of its parts are.
fn is_known(model: &Model, word: &str) -> bool {
    const SMALL: &[&str] = &["on", "in", "off", "to", "by", "up", "out", "non", "pre", "low", "one", "two", "end", "run", "max", "min"];
    let is_a_part = |part: &str| is_english(part) || model.weights.contains_key(&stem(part));
    let is_joined = word.contains('-');
    word.split('-')
        .all(|part| !part.is_empty() && (is_a_part(part) || is_joined && SMALL.contains(&part)))
}

/// The English word in `mag-connect`, `nagre-reset`, `iconnect` or `nagbiblink`. Tagalog says the
/// first sound twice where something goes on.
fn without_what_is_before(model: &Model, tongue: Tongue, word: &str) -> Option<String> {
    let of_bisaya: &[&str] = if tongue == Tongue::Bisaya { BEFORE_IN_BISAYA } else { &[] };
    if let Some((begins, last)) = word.split_once('-').map(|(begins, _)| begins).zip(word.rsplit('-').next()) {
        let twice = |before: &&str| begins.strip_prefix(*before).is_some_and(|sound| sound.len() <= 3 && (sound.is_empty() || last.starts_with(&sound[..1])));
        let is_a_verb = BEFORE.iter().chain(of_bisaya).any(twice);
        // `nag-eerror`: the first sound stands twice behind the hyphen as well.
        let once = last.get(1..).filter(|once| once.len() >= 4 && once.as_bytes()[0] == last.as_bytes()[0]);
        let named = [Some(last), once].into_iter().flatten().find(|word| word.len() >= 2 && is_known(model, word));
        return named.filter(|_| is_a_verb).map(str::to_string);
    }
    BEFORE.iter().chain(of_bisaya).find_map(|before| {
        let rest = word.strip_prefix(before)?;
        // Two letters begin many a word: `nareset` and `maupload` want a longer rest.
        let least = match before.len() {
            1 => 4,
            2 => 5,
            _ => 3,
        };
        if rest.len() >= least && is_known(model, rest) {
            return Some(rest.to_string());
        }
        let first = rest.chars().next()?;
        (1..=3)
            .filter_map(|long| rest.get(long..))
            .find(|once| once.len() >= 4 && once.starts_with(first) && is_known(model, once))
            .map(str::to_string)
    })
}

/// What two or three words say together, and none of them says alone. "Oras" is the time and the hour, and "buksan" opens a
/// door and switches on a light.
const TOGETHER_SAY: &[(&str, &str)] = &[
    ("kada oras", "every hour"),
    ("bawat oras", "every hour"),
    ("isang oras", "1 hour"),
    ("dalawang oras", "2 hours"),
    ("tatlong oras", "3 hours"),
    ("paikot ikot", "paikot-ikot"),
    ("na may", "with"),
    ("mas mataas sa", "above"),
    ("pinaka maliit", "smallest"),
    ("pinaka malaki", "largest"),
    ("pinaka mataas", "highest"),
    ("pinaka mababa", "lowest"),
    ("mas mababa sa", "below"),
    ("higit sa", "above"),
    ("lagpas sa", "above"),
    ("paano kung", "what if"),
    ("pano kung", "what if"),
    ("para saan", "what is the use of"),
    ("ilan ang pwede", "how many can"),
    ("ilan pwede", "how many can"),
    ("ilang", "how many"),
];

/// The things that are opened, and not switched on.
const OPENED: &[&str] = &["door", "window", "gate", "drawer", "lid"];

/// The question with its Tagalog read as English, or as it is when there is none in it.
pub(super) fn in_english(question: &str) -> Cow<'_, str> {
    let Some(tongue) = tongue_of(question) else {
        return Cow::Borrowed(question);
    };
    let mut said = super::wires::in_one_piece(question);
    for (typed, read) in TOGETHER_SAY {
        // Whole words only: "kailangan" is a need, and has "ilang" in it.
        let small = said.to_ascii_lowercase();
        let ends = |letter: Option<char>| letter.is_none_or(|letter| !letter.is_alphanumeric());
        let is_whole = |at: usize| ends(small[..at].chars().next_back()) && ends(small[at + typed.len()..].chars().next());
        if let Some((at, _)) = small.match_indices(typed).find(|(at, _)| is_whole(*at)) {
            said.replace_range(at..at + typed.len(), read);
        }
    }
    let mut read = word_by_word(&said, tongue);
    for thing in OPENED {
        read = read.replace(&format!("turn on {thing}"), &format!("open {thing}"));
    }
    // What turns round on a display runs across it.
    read = read.replace("turn text", "scroll text");
    Cow::Owned(read)
}

/// The question, one word after the other.
fn word_by_word(question: &str, tongue: Tongue) -> String {
    let model = model();
    let mut read = String::with_capacity(question.len());
    let mut before = String::new();
    // What stands right before the next word: the `&` of `&self`. And whether that word stands right
    // behind what was read, as the `3v` of `3.3v` does.
    let mut opens = "";
    let mut is_joined = true;
    for piece in pieces(question) {
        if !piece.starts_with(is_of_a_word) {
            let mut signs: Vec<&str> = piece.split_whitespace().collect();
            if !read.is_empty() && !piece.starts_with(char::is_whitespace) {
                read.push_str(signs.remove(0));
            }
            let has_a_gap = piece.contains(char::is_whitespace);
            let is_open = has_a_gap && !piece.ends_with(char::is_whitespace);
            opens = if is_open { signs.pop().unwrap_or("") } else { "" };
            // A sign that stands by itself is what is asked about: the `;` of "expected `;` daw".
            if has_a_gap && !read.is_empty() {
                for alone in signs {
                    read.push(' ');
                    read.push_str(alone);
                }
            }
            is_joined &= !has_a_gap;
            continue;
        }
        let word = in_english_word(model, tongue, piece).filter(|word| *word != before);
        if let Some(word) = &word {
            if !is_joined && !read.is_empty() {
                read.push(' ');
            }
            read.push_str(opens);
            read.push_str(word);
            before.clone_from(word);
        }
        opens = "";
        is_joined = word.is_some();
    }
    if !opens.is_empty() {
        read.push(' ');
        read.push_str(opens);
    }
    read
}

/// One word of a question in Taglish as she reads it. Nothing for one that says nothing to a note.
fn in_english_word(model: &Model, tongue: Tongue, piece: &str) -> Option<String> {
    let small = piece.to_lowercase();
    if let Some(english) = stands_for(tongue, &small) {
        return (!english.is_empty()).then(|| english.to_string());
    }
    // "Paki-sindi", "pa-on", "i-off": a word of the list, or one of the two that a switch knows, behind what makes a verb of it.
    if let Some((begins, rest)) = small.split_once('-') {
        if BEFORE.iter().chain(BEFORE_IN_BISAYA).any(|before| *before == begins) {
            let of_a_switch = [("on", "turn on"), ("off", "turn off")].into_iter().find(|(word, _)| *word == rest).map(|(_, english)| english);
            let of_the_list = stands_for(tongue, rest).filter(|english| !english.is_empty());
            if let Some(english) = of_a_switch.or(of_the_list) {
                return Some(english.to_string());
            }
        }
    }
    // `mag-Rust`, `i-ESP32`: the name keeps its letters, and what makes a verb of it goes.
    if let Some((begins, name)) = piece.split_once('-') {
        let begins = begins.to_lowercase();
        let is_a_verb = BEFORE.iter().chain(BEFORE_IN_BISAYA).any(|before| *before == begins);
        if is_a_verb && name.len() >= 2 && name.starts_with(|letter: char| letter.is_uppercase()) {
            return Some(name.to_string());
        }
    }
    let is_a_name = piece.contains('_') || piece.chars().any(|letter| letter.is_ascii_digit() || letter.is_uppercase());
    if is_a_name || super::wires::is_of_a_name(&small) {
        return Some(piece.to_string());
    }
    if let Some(verb) = without_what_is_before(model, tongue, &small).filter(|_| small.contains('-') || !is_known(model, &small)) {
        return Some(verb);
    }
    if is_known(model, &small) {
        return Some(piece.to_string());
    }
    // A slip in a word of the subject is put right: `resitor`. A short word of Tagalog is near to
    // too many others.
    model.put_right(piece).filter(|_| small.len() >= 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_that_is_not_tagalog_is_left_alone() {
        for question in [
            "how do i blink an led?",
            "what is a pin map",
            "why is SDA high, and may I pull it down",
            "what is a lang item",
            "is Na a pin",
        ] {
            assert!(matches!(in_english(question), Cow::Borrowed(same) if same == question), "{question}");
        }
    }

    #[test]
    fn no_word_stands_for_two_things() {
        for (table, telling) in [(WORDS, TELLING), (BISAYA, TELLING_BISAYA)] {
            let mut seen: HashMap<&str, &str> = HashMap::new();
            for line in table.lines() {
                let (english, others) = line.split_once(':').unwrap();
                for word in others.split_whitespace() {
                    if let Some(other) = seen.insert(word, english) {
                        panic!("{word} stands for `{other}` and for `{english}`");
                    }
                }
            }
            for word in telling {
                assert!(seen.contains_key(word), "{word} is telling and has no English");
            }
        }
    }

    #[test]
    fn a_question_is_read_in_the_tongue_it_is_written_in() {
        for (question, tongue) in [
            ("unsaon pag-connect ang servo sa board", Some(Tongue::Bisaya)),
            ("nganong dili mo-blink ang led", Some(Tongue::Bisaya)),
            ("asa ang ground", Some(Tongue::Bisaya)),
            ("bakit hindi gumana ang led ko", Some(Tongue::Tagalog)),
            ("paano i-connect ang servo sa board", Some(Tongue::Tagalog)),
            ("how do I connect a servo", None),
        ] {
            assert_eq!(tongue_of(question), tongue, "{question}");
        }
        // To buy here, and to change there.
        assert_eq!(stands_for(Tongue::Bisaya, "palit"), Some("buy"));
        assert_eq!(stands_for(Tongue::Tagalog, "palitan"), Some("change"));
        assert_eq!(stands_for(Tongue::Bisaya, "gumana"), Some("work"), "what the two share is looked up there");
    }

    #[test]
    fn what_a_student_in_butuan_texts_is_read_as_english() {
        if crate::sense::encoder().is_none() {
            return;
        }
        for (typed, read) in [
            ("unsaon pag-connect ang servo sa board?", "how connect servo board?"),
            ("nganong dili mo-blink ang akong led", "why not blink led"),
            ("Unsay pasabot sa error nga cannot move out", "what meaning error cannot move out"),
            ("asa ibutang ang ground wire", "where put ground wire"),
            ("dli mu-upload ang code, unsay buhaton", "not upload code, what do"),
            ("Pwede ba nga duha ka led ang dungan mo-blink?", "can two led at the same time blink?"),
            ("Ngano wala may suga ang board pag-plug nako?", "why no light board plug?"),
            ("unsa ang kalainan sa i2c ug spi", "what difference i2c and spi"),
        ] {
            assert_eq!(in_english(typed), read, "{typed}");
        }
    }

    #[test]
    fn what_a_filipino_student_texts_is_read_as_english() {
        if crate::sense::encoder().is_none() {
            return;
        }
        for (typed, read) in [
            ("paano i-connect yung servo sa board?", "how connect servo board?"),
            ("bakit ayaw gumana ng code ko", "why does not work code"),
            ("ano pinagkaiba ng analog at digital na sensor", "what difference analog and digital sensor"),
            ("pwede ba mag-blink ng dalawang led na sabay", "can blink two led at the same time"),
            ("bakit nag-eerror sa println!", "why error println!"),
            ("bakit nagbiblink yung GPIO8", "why blink GPIO8"),
            ("sir pano po ba gumamit ng ws2812", "how use ws2812"),
            ("kailangan ba ng pull-up sa 3.3v na button?", "need pull-up 3.3v button?"),
            ("kailangan ba ng resistor", "need resistor"),
            ("paano gamitin ang wait_ms(500) at input-only na pin", "how use wait_ms(500) and input-only pin"),
            ("sir, bakit &self yung unang parameter?", "why &self first parameter?"),
            ("ano ibig sabihin ng expected `;`", "what meaning say expected `;`"),
            ("bakit expected `;` daw", "why expected `;`"),
            ("Okay lang ba mag-Rust sa ESP32?", "Okay only Rust ESP32?"),
            ("bakit mas mabagal yung on-target tests kaysa sa host tests?", "why more slow on-target tests than host tests?"),
            ("pano ko machecheck kung gumagana yung interrupt?", "how check if work interrupt?"),
            ("bakit hindi naupload yung code", "why not upload code"),
            ("bakit nareset yung board pag may wifi", "why reset board when there is wifi"),
            ("di nadetect yung port, ano gagawin", "not detect port, what make"),
            // Round 24: what somebody wants made, and not only what is asked.
            ("paki-blink yung led sa pin 13", "blink led pin 13"),
            ("paki-sindi yung led kapag may tao", "turn on led when there is person"),
            ("pa-on naman ng relay pag madilim yung paligid", "turn on relay when dark around"),
            ("buksan mo yung pinto kapag pinindot yung button", "open door when press button"),
            ("ipakita yung init sa lcd kada oras", "shows heat lcd every hour"),
            ("kung mas mataas sa 30 yung temperature buksan yung fan", "if above 30 temperature turn on fan"),
            // Round 30: the name of a part that is letters only, and no word of any list.
            ("paano mag code ng ssr", "how code ssr"),
            ("pano gumamit ng atomizer", "how use atomizer"),
        ] {
            assert_eq!(in_english(typed), read, "{typed}");
        }
    }
}
